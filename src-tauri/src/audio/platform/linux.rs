use crate::audio::processor::{f32_to_i16, i16_to_f32, linear_resample, merge_to_mono};
use crate::audio::{CaptureHandle, PcmSender};
use crate::types::{AppConfig, AudioSource};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, Stream, SupportedStreamConfig};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

const TARGET_SAMPLE_RATE: u32 = 16_000;

pub struct LinuxCapture {
    stopped: Arc<AtomicBool>,
    _stream: Stream,
}

impl CaptureHandle for LinuxCapture {
    fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
    }
}

pub async fn start(config: &AppConfig, tx: PcmSender) -> Result<Box<dyn CaptureHandle>, String> {
    let host = cpal::default_host();

    let device = match config.audio_source {
        AudioSource::SystemOutput => find_monitor_device(&host)?,
        AudioSource::Microphone => host
            .default_input_device()
            .ok_or("No default input device")?,
    };

    start_cpal_capture(device, config, tx)
}

fn find_monitor_device(host: &cpal::Host) -> Result<cpal::Device, String> {
    let devices = host.input_devices().map_err(|err| err.to_string())?;

    devices
        .filter_map(|device| {
            let name = device.name().ok()?;
            if is_monitor_device_name(&name) {
                Some(device)
            } else {
                None
            }
        })
        .next()
        .ok_or_else(|| "No PipeWire/PulseAudio monitor input device found".to_string())
}

fn is_monitor_device_name(name: &str) -> bool {
    name.to_ascii_lowercase().contains(".monitor")
}

fn start_cpal_capture(
    device: cpal::Device,
    config: &AppConfig,
    tx: PcmSender,
) -> Result<Box<dyn CaptureHandle>, String> {
    let supported_config = device
        .default_input_config()
        .map_err(|err| err.to_string())?;
    let src_rate = supported_config.sample_rate().0;
    let channels = supported_config.channels() as usize;
    let chunk_samples = ((TARGET_SAMPLE_RATE as u64 * config.chunk_ms as u64) / 1000) as usize;
    let chunk_samples = chunk_samples.max(1);

    let stopped = Arc::new(AtomicBool::new(false));
    let pending = Arc::new(Mutex::new(Vec::with_capacity(chunk_samples * 2)));

    let stream = match supported_config.sample_format() {
        SampleFormat::I16 => build_stream::<i16>(
            &device,
            &supported_config,
            channels,
            src_rate,
            chunk_samples,
            tx.clone(),
            stopped.clone(),
            pending.clone(),
        )?,
        SampleFormat::U16 => build_stream::<u16>(
            &device,
            &supported_config,
            channels,
            src_rate,
            chunk_samples,
            tx.clone(),
            stopped.clone(),
            pending.clone(),
        )?,
        SampleFormat::F32 => build_stream::<f32>(
            &device,
            &supported_config,
            channels,
            src_rate,
            chunk_samples,
            tx,
            stopped.clone(),
            pending,
        )?,
        sample_format => {
            return Err(format!("Unsupported Linux sample format '{sample_format}'"));
        }
    };

    stream.play().map_err(|err| err.to_string())?;

    Ok(Box::new(LinuxCapture {
        stopped,
        _stream: stream,
    }))
}

fn build_stream<T>(
    device: &cpal::Device,
    supported_config: &SupportedStreamConfig,
    channels: usize,
    src_rate: u32,
    chunk_samples: usize,
    tx: PcmSender,
    stopped: Arc<AtomicBool>,
    pending: Arc<Mutex<Vec<i16>>>,
) -> Result<Stream, String>
where
    T: Sample + cpal::SizedSample,
    i16: FromSample<T>,
{
    let stream_config = supported_config.config();

    device
        .build_input_stream(
            &stream_config,
            move |data: &[T], _| {
                if stopped.load(Ordering::SeqCst) {
                    return;
                }

                if let Err(err) =
                    process_input::<T>(data, channels, src_rate, chunk_samples, &tx, &pending)
                {
                    tracing::warn!("dropping audio chunk: {err}");
                }
            },
            |err| tracing::error!("audio stream error: {err}"),
            None,
        )
        .map_err(|err| err.to_string())
}

fn process_input<T>(
    data: &[T],
    channels: usize,
    src_rate: u32,
    chunk_samples: usize,
    tx: &PcmSender,
    pending: &Arc<Mutex<Vec<i16>>>,
) -> Result<(), String>
where
    T: Sample,
    i16: FromSample<T>,
{
    let input: Vec<i16> = data.iter().copied().map(i16::from_sample).collect();
    let mono = merge_to_mono(&input, channels)?;
    let pcm = if src_rate == TARGET_SAMPLE_RATE {
        mono
    } else {
        let resampled = linear_resample(&i16_to_f32(&mono), src_rate, TARGET_SAMPLE_RATE)?;
        f32_to_i16(&resampled)
    };

    let mut pending = pending
        .lock()
        .map_err(|_| "audio buffer lock poisoned".to_string())?;
    pending.extend_from_slice(&pcm);

    while pending.len() >= chunk_samples {
        let bytes: Vec<u8> = pending
            .drain(..chunk_samples)
            .flat_map(|sample| sample.to_le_bytes())
            .collect();

        if tx.try_send(bytes).is_err() {
            tracing::warn!("dropping audio chunk because PCM channel is full or closed");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_monitor_device_names_case_insensitively() {
        assert!(is_monitor_device_name(
            "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor"
        ));
        assert!(is_monitor_device_name("PIPEWIRE.SINK.MONITOR"));
        assert!(!is_monitor_device_name("Built-in Audio Analog Stereo"));
    }
}
