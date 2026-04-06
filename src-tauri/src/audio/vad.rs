use webrtc_vad::{SampleRate, Vad, VadMode};

const FRAME_SAMPLES: usize = 320;
const BYTES_PER_SAMPLE: usize = 2;
const FRAME_BYTES: usize = FRAME_SAMPLES * BYTES_PER_SAMPLE;

pub struct VadFilter {
    vad: Vad,
    buffer: Vec<u8>,
    active: bool,
}

impl VadFilter {
    pub fn new() -> Result<Self, String> {
        let vad = Vad::new_with_rate_and_mode(SampleRate::Rate16kHz, VadMode::Quality);

        Ok(Self {
            vad,
            buffer: Vec::new(),
            active: false,
        })
    }

    pub fn filter(&mut self, audio_bytes: &[u8]) -> Option<Vec<u8>> {
        let voiced = collect_voiced_frames(&mut self.buffer, audio_bytes, |samples| {
            self.vad.is_voice_segment(samples) == Ok(true)
        });

        self.active = voiced.is_some();
        voiced
    }
}

fn collect_voiced_frames<F>(
    buffer: &mut Vec<u8>,
    audio_bytes: &[u8],
    mut is_voice: F,
) -> Option<Vec<u8>>
where
    F: FnMut(&[i16]) -> bool,
{
    buffer.extend_from_slice(audio_bytes);

    let mut voiced = Vec::new();
    let mut processed = 0;

    while buffer.len().saturating_sub(processed) >= FRAME_BYTES {
        let frame = &buffer[processed..processed + FRAME_BYTES];
        let samples: Vec<i16> = frame
            .chunks_exact(BYTES_PER_SAMPLE)
            .map(|bytes| i16::from_le_bytes([bytes[0], bytes[1]]))
            .collect();

        if is_voice(&samples) {
            voiced.extend_from_slice(frame);
        }

        processed += FRAME_BYTES;
    }

    if processed > 0 {
        buffer.drain(..processed);
    }

    (!voiced.is_empty()).then_some(voiced)
}

#[cfg(test)]
mod tests {
    use super::{collect_voiced_frames, VadFilter, FRAME_BYTES};

    #[test]
    fn vad_filter_initializes() {
        VadFilter::new().expect("VAD should initialize");
    }

    #[test]
    fn collect_voiced_frames_buffers_incomplete_frames() {
        let mut buffer = Vec::new();
        let partial = vec![0_u8; FRAME_BYTES / 2];

        assert_eq!(collect_voiced_frames(&mut buffer, &partial, |_| true), None);
        assert_eq!(buffer, partial);
    }

    #[test]
    fn collect_voiced_frames_returns_completed_voiced_frame_across_calls() {
        let mut buffer = Vec::new();
        let first_half = vec![1_u8; FRAME_BYTES / 2];
        let second_half = vec![2_u8; FRAME_BYTES / 2];

        assert_eq!(
            collect_voiced_frames(&mut buffer, &first_half, |_| true),
            None
        );

        let voiced = collect_voiced_frames(&mut buffer, &second_half, |_| true).unwrap();
        assert_eq!(voiced.len(), FRAME_BYTES);
        assert_eq!(&voiced[..FRAME_BYTES / 2], &first_half);
        assert_eq!(&voiced[FRAME_BYTES / 2..], &second_half);
        assert!(buffer.is_empty());
    }

    #[test]
    fn collect_voiced_frames_skips_unvoiced_complete_frames() {
        let mut buffer = Vec::new();
        let silence = vec![0_u8; FRAME_BYTES];

        assert_eq!(
            collect_voiced_frames(&mut buffer, &silence, |_| false),
            None
        );
        assert!(buffer.is_empty());
    }

    #[test]
    fn vad_filter_handles_silence_frame_without_panicking() {
        let mut vad = VadFilter::new().expect("VAD should initialize");
        let silence = vec![0_u8; FRAME_BYTES];

        let _ = vad.filter(&silence);
    }
}
