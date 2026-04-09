use crate::audio::processor::{f32_to_i16, i16_to_f32, linear_resample, merge_to_mono};
use crate::audio::{CaptureHandle, PcmSender};
use crate::types::{AppConfig, AudioSource, MacOsAudioBackend};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, Stream, SupportedStreamConfig};
use screencapturekit::cm::{AudioBufferList, CMSampleBuffer};
use screencapturekit::prelude::*;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

const TARGET_SAMPLE_RATE: u32 = 16_000;
const TARGET_CHANNEL_COUNT: usize = 1;
const TARGET_BITS_PER_CHANNEL: u32 = 16;

#[derive(Debug, Clone, Copy, PartialEq)]
enum CaptureRoute {
    ScreenCaptureKit,
    BlackHole,
    Microphone,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct SckitAudioFormat {
    sample_rate: u32,
    channel_count: usize,
    bits_per_channel: u32,
    is_float: bool,
    is_big_endian: bool,
}

enum BackendHandle {
    Cpal(Stream),
    ScreenCaptureKit(SCStream),
}

pub struct MacOsCapture {
    stopped: Arc<AtomicBool>,
    backend: Mutex<Option<BackendHandle>>,
}

impl CaptureHandle for MacOsCapture {
    fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);

        let Ok(mut backend) = self.backend.lock() else {
            tracing::warn!("failed to lock macOS capture backend during stop");
            return;
        };

        match backend.take() {
            Some(BackendHandle::ScreenCaptureKit(stream)) => {
                if let Err(err) = stream.stop_capture() {
                    tracing::warn!("failed to stop ScreenCaptureKit stream: {err}");
                }
            }
            Some(BackendHandle::Cpal(_stream)) => {}
            None => {}
        }
    }
}

pub async fn start(config: &AppConfig, tx: PcmSender) -> Result<Box<dyn CaptureHandle>, String> {
    match select_capture_route(config) {
        CaptureRoute::ScreenCaptureKit => start_sckit(config, tx),
        CaptureRoute::BlackHole => start_blackhole(config, tx),
        CaptureRoute::Microphone => start_mic(config, tx),
    }
}

fn select_capture_route(config: &AppConfig) -> CaptureRoute {
    match config.audio_source {
        AudioSource::Microphone => CaptureRoute::Microphone,
        AudioSource::SystemOutput => match config.macos_audio_backend {
            MacOsAudioBackend::ScreenCaptureKit => CaptureRoute::ScreenCaptureKit,
            MacOsAudioBackend::BlackHole => CaptureRoute::BlackHole,
        },
    }
}

fn start_sckit(app_config: &AppConfig, tx: PcmSender) -> Result<Box<dyn CaptureHandle>, String> {
    if !crate::permissions::current_screen_recording_access_granted() {
        return Err(crate::permissions::screen_recording_denied_message().to_string());
    }

    let content = SCShareableContent::get()
        .map_err(|_| crate::permissions::screen_recording_restart_required_message().to_string())?;
    let display = content
        .displays()
        .into_iter()
        .next()
        .ok_or_else(|| "No shareable display available for ScreenCaptureKit".to_string())?;

    let filter = SCContentFilter::create()
        .with_display(&display)
        .with_excluding_windows(&[])
        .build();

    let stream_config = SCStreamConfiguration::new()
        .with_captures_audio(true)
        .with_sample_rate(TARGET_SAMPLE_RATE as i32)
        .with_channel_count(TARGET_CHANNEL_COUNT as i32);

    let stopped = Arc::new(AtomicBool::new(false));
    let handler_stopped = stopped.clone();
    let pending = Arc::new(Mutex::new(Vec::new()));
    let chunk_bytes = chunk_byte_len(
        TARGET_SAMPLE_RATE,
        TARGET_BITS_PER_CHANNEL,
        app_config.chunk_ms,
    );
    let mut stream = SCStream::new(&filter, &stream_config);

    let handler_added = stream.add_output_handler(
        move |sample: CMSampleBuffer, of_type: SCStreamOutputType| {
            if handler_stopped.load(Ordering::SeqCst)
                || !matches!(of_type, SCStreamOutputType::Audio)
            {
                return;
            }

            let format = match extract_sckit_format(&sample) {
                Ok(format) => format,
                Err(err) => {
                    tracing::warn!("dropping ScreenCaptureKit audio sample: {err}");
                    return;
                }
            };

            let Some(audio_buffers) = sample.audio_buffer_list() else {
                return;
            };

            let mono = match decode_sckit_audio_to_mono_f32(&audio_buffers, format) {
                Ok(mono) => mono,
                Err(err) => {
                    tracing::warn!("dropping ScreenCaptureKit audio sample: {err}");
                    return;
                }
            };

            let pcm = if format.sample_rate == TARGET_SAMPLE_RATE {
                f32_to_i16(&mono)
            } else {
                match linear_resample(&mono, format.sample_rate, TARGET_SAMPLE_RATE) {
                    Ok(resampled) => f32_to_i16(&resampled),
                    Err(err) => {
                        tracing::warn!("dropping ScreenCaptureKit audio sample: {err}");
                        return;
                    }
                }
            };

            let bytes: Vec<u8> = pcm.iter().flat_map(|sample| sample.to_le_bytes()).collect();
            if let Err(err) = emit_chunked_bytes(&bytes, chunk_bytes, &tx, &pending) {
                tracing::warn!("dropping ScreenCaptureKit audio chunk: {err}");
            }
        },
        SCStreamOutputType::Audio,
    );

    if handler_added.is_none() {
        return Err("Failed to register ScreenCaptureKit audio output handler".into());
    }

    stream.start_capture().map_err(|err| err.to_string())?;

    Ok(Box::new(MacOsCapture {
        stopped,
        backend: Mutex::new(Some(BackendHandle::ScreenCaptureKit(stream))),
    }))
}

fn extract_sckit_format(sample: &CMSampleBuffer) -> Result<SckitAudioFormat, String> {
    let format = sample
        .format_description()
        .ok_or_else(|| "missing ScreenCaptureKit format description".to_string())?;

    let sample_rate = format
        .audio_sample_rate()
        .ok_or_else(|| "missing ScreenCaptureKit sample rate".to_string())?;
    let channel_count = format
        .audio_channel_count()
        .ok_or_else(|| "missing ScreenCaptureKit channel count".to_string())?;
    let bits_per_channel = format
        .audio_bits_per_channel()
        .ok_or_else(|| "missing ScreenCaptureKit bits per channel".to_string())?;

    if sample_rate <= 0.0 {
        return Err("ScreenCaptureKit reported invalid sample rate".into());
    }

    if channel_count == 0 {
        return Err("ScreenCaptureKit reported zero channels".into());
    }

    Ok(SckitAudioFormat {
        sample_rate: sample_rate.round() as u32,
        channel_count: channel_count as usize,
        bits_per_channel,
        is_float: format.audio_is_float(),
        is_big_endian: format.audio_is_big_endian(),
    })
}

fn decode_sckit_audio_to_mono_f32(
    audio_buffers: &AudioBufferList,
    format: SckitAudioFormat,
) -> Result<Vec<f32>, String> {
    if format.is_big_endian {
        return Err("big-endian ScreenCaptureKit PCM is not supported".into());
    }

    match audio_buffers.num_buffers() {
        0 => Ok(Vec::new()),
        1 => decode_interleaved_sckit_buffer(
            audio_buffers
                .get(0)
                .ok_or_else(|| "missing ScreenCaptureKit audio buffer".to_string())?
                .data(),
            format,
        ),
        count if count == format.channel_count => {
            decode_planar_sckit_buffers(audio_buffers, format)
        }
        count => Err(format!(
            "unsupported ScreenCaptureKit buffer layout: {count} buffers for {} channels",
            format.channel_count
        )),
    }
}

fn decode_interleaved_sckit_buffer(
    bytes: &[u8],
    format: SckitAudioFormat,
) -> Result<Vec<f32>, String> {
    let samples = decode_sckit_samples(bytes, format)?;

    if format.channel_count == 1 {
        return Ok(samples);
    }

    if samples.len() % format.channel_count != 0 {
        return Err("interleaved ScreenCaptureKit buffer does not align to channels".into());
    }

    Ok(samples
        .chunks_exact(format.channel_count)
        .map(|frame| frame.iter().sum::<f32>() / format.channel_count as f32)
        .collect())
}

fn decode_planar_sckit_buffers(
    audio_buffers: &AudioBufferList,
    format: SckitAudioFormat,
) -> Result<Vec<f32>, String> {
    let mut channels = Vec::with_capacity(format.channel_count);

    for index in 0..format.channel_count {
        let buffer = audio_buffers
            .get(index)
            .ok_or_else(|| format!("missing ScreenCaptureKit channel buffer {index}"))?;
        channels.push(decode_sckit_samples(buffer.data(), format)?);
    }

    let frame_len = channels
        .first()
        .map(Vec::len)
        .ok_or_else(|| "missing ScreenCaptureKit channel data".to_string())?;

    if channels.iter().any(|channel| channel.len() != frame_len) {
        return Err("ScreenCaptureKit planar buffers have mismatched lengths".into());
    }

    let mut mono = Vec::with_capacity(frame_len);
    for sample_idx in 0..frame_len {
        let sum: f32 = channels.iter().map(|channel| channel[sample_idx]).sum();
        mono.push(sum / format.channel_count as f32);
    }

    Ok(mono)
}

fn decode_sckit_samples(bytes: &[u8], format: SckitAudioFormat) -> Result<Vec<f32>, String> {
    match (format.bits_per_channel, format.is_float) {
        (16, false) => {
            if bytes.len() % 2 != 0 {
                return Err("received misaligned 16-bit ScreenCaptureKit PCM".into());
            }

            let samples: Vec<i16> = bytes
                .chunks_exact(2)
                .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
                .collect();
            Ok(i16_to_f32(&samples))
        }
        (32, true) => {
            if bytes.len() % 4 != 0 {
                return Err("received misaligned 32-bit float ScreenCaptureKit PCM".into());
            }

            Ok(bytes
                .chunks_exact(4)
                .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
                .collect())
        }
        (32, false) => {
            if bytes.len() % 4 != 0 {
                return Err("received misaligned 32-bit integer ScreenCaptureKit PCM".into());
            }

            Ok(bytes
                .chunks_exact(4)
                .map(|chunk| {
                    let sample = i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                    (sample as f32 / i32::MAX as f32).clamp(-1.0, 1.0)
                })
                .collect())
        }
        (bits, is_float) => Err(format!(
            "unsupported ScreenCaptureKit PCM format: bits={bits}, float={is_float}"
        )),
    }
}

fn chunk_byte_len(sample_rate: u32, bits_per_channel: u32, chunk_ms: u32) -> usize {
    let sample_count = ((sample_rate as u64 * chunk_ms as u64) / 1000).max(1) as usize;
    sample_count * (bits_per_channel as usize / 8)
}

fn emit_chunked_bytes(
    bytes: &[u8],
    chunk_bytes: usize,
    tx: &PcmSender,
    pending: &Arc<Mutex<Vec<u8>>>,
) -> Result<(), String> {
    if bytes.len() % (TARGET_BITS_PER_CHANNEL as usize / 8) != 0 {
        return Err("received misaligned PCM bytes from ScreenCaptureKit".into());
    }

    let mut pending = pending
        .lock()
        .map_err(|_| "ScreenCaptureKit PCM buffer lock poisoned".to_string())?;
    pending.extend_from_slice(bytes);

    while pending.len() >= chunk_bytes {
        let chunk: Vec<u8> = pending.drain(..chunk_bytes).collect();
        if tx.try_send(chunk).is_err() {
            tracing::warn!(
                "dropping ScreenCaptureKit audio chunk because PCM channel is full or closed"
            );
        }
    }

    Ok(())
}

fn start_blackhole(config: &AppConfig, tx: PcmSender) -> Result<Box<dyn CaptureHandle>, String> {
    let host = cpal::host_from_id(cpal::HostId::CoreAudio).map_err(|err| err.to_string())?;
    let device = find_blackhole_device(&host)?;
    start_cpal_capture(device, config, tx)
}

fn start_mic(config: &AppConfig, tx: PcmSender) -> Result<Box<dyn CaptureHandle>, String> {
    let host = cpal::host_from_id(cpal::HostId::CoreAudio).map_err(|err| err.to_string())?;
    let device = host
        .default_input_device()
        .ok_or("No default input device")?;
    start_cpal_capture(device, config, tx)
}

fn find_blackhole_device(host: &cpal::Host) -> Result<cpal::Device, String> {
    let mut devices = host.input_devices().map_err(|err| err.to_string())?;

    devices
        .find(|device| {
            device
                .name()
                .map(|name| name.contains("BlackHole"))
                .unwrap_or(false)
        })
        .ok_or_else(|| "No BlackHole input device found".to_string())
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
            return Err(format!(
                "Unsupported CoreAudio sample format '{sample_format}'"
            ));
        }
    };

    stream.play().map_err(|err| err.to_string())?;

    Ok(Box::new(MacOsCapture {
        stopped,
        backend: Mutex::new(Some(BackendHandle::Cpal(stream))),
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
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;

    #[test]
    fn capture_route_matches_audio_source_and_backend() {
        let mut config = AppConfig::default();

        assert!(matches!(
            select_capture_route(&config),
            CaptureRoute::ScreenCaptureKit
        ));

        config.macos_audio_backend = MacOsAudioBackend::BlackHole;
        assert!(matches!(
            select_capture_route(&config),
            CaptureRoute::BlackHole
        ));

        config.audio_source = AudioSource::Microphone;
        assert!(matches!(
            select_capture_route(&config),
            CaptureRoute::Microphone
        ));
    }

    #[test]
    fn process_input_emits_full_chunk_as_le_pcm() {
        let (tx, mut rx) = mpsc::channel(1);
        let pending = Arc::new(Mutex::new(Vec::new()));

        process_input::<i16>(&[1000, -1000, 2000, -2000], 2, 16_000, 2, &tx, &pending).unwrap();

        let bytes = rx.try_recv().unwrap();
        assert_eq!(bytes, vec![0, 0, 0, 0]);
        assert!(pending.lock().unwrap().is_empty());
    }

    #[test]
    fn decode_sckit_samples_decodes_signed_i16_pcm() {
        let format = SckitAudioFormat {
            sample_rate: 16_000,
            channel_count: 1,
            bits_per_channel: 16,
            is_float: false,
            is_big_endian: false,
        };

        let pcm = decode_sckit_samples(&[0xFF, 0x7F, 0x00, 0x80], format).unwrap();
        assert_eq!(pcm.len(), 2);
        assert!(pcm[0] > 0.99);
        assert_eq!(pcm[1], -1.0);
    }

    #[test]
    fn decode_sckit_interleaved_float_audio_to_mono() {
        let format = SckitAudioFormat {
            sample_rate: 48_000,
            channel_count: 2,
            bits_per_channel: 32,
            is_float: true,
            is_big_endian: false,
        };
        let bytes: Vec<u8> = [0.25f32, -0.25, 0.75, -0.75]
            .into_iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();

        let mono = decode_interleaved_sckit_buffer(&bytes, format).unwrap();
        assert_eq!(mono, vec![0.0, 0.0]);
    }

    #[test]
    fn emit_chunked_bytes_buffers_until_full_chunk() {
        let (tx, mut rx) = mpsc::channel(1);
        let pending = Arc::new(Mutex::new(Vec::new()));

        emit_chunked_bytes(&[1, 0], 4, &tx, &pending).unwrap();
        assert!(rx.try_recv().is_err());

        emit_chunked_bytes(&[2, 0], 4, &tx, &pending).unwrap();
        assert_eq!(rx.try_recv().unwrap(), vec![1, 0, 2, 0]);
        assert!(pending.lock().unwrap().is_empty());
    }
}
