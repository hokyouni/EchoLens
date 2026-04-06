/// Merge multi-channel interleaved i16 PCM to mono by averaging channels.
/// Input: [L0, R0, L1, R1, ...] for 2 channels
/// Output: [avg0, avg1, ...]
pub fn merge_to_mono(samples: &[i16], channels: usize) -> Result<Vec<i16>, String> {
    if channels == 0 {
        return Err("channels must be greater than zero".into());
    }

    if channels == 1 {
        return Ok(samples.to_vec());
    }

    if samples.len() % channels != 0 {
        return Err("samples length must be divisible by channels".into());
    }

    Ok(samples
        .chunks_exact(channels)
        .map(|frame| {
            let sum: i32 = frame.iter().map(|&s| s as i32).sum();
            (sum / channels as i32) as i16
        })
        .collect())
}

/// Resample mono f32 samples from src_rate to 16000 Hz using linear interpolation.
/// For production quality, use rubato::SincFixedIn instead (see rubato_resample).
pub fn linear_resample(input: &[f32], src_rate: u32, dst_rate: u32) -> Result<Vec<f32>, String> {
    if src_rate == 0 {
        return Err("source sample rate must be non-zero".into());
    }

    if dst_rate == 0 {
        return Err("destination sample rate must be non-zero".into());
    }

    if src_rate == dst_rate {
        return Ok(input.to_vec());
    }

    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = (input.len() as f64 / ratio).round() as usize;

    Ok((0..out_len)
        .map(|i| {
            let src_pos = i as f64 * ratio;
            let src_idx = src_pos as usize;
            let frac = (src_pos - src_idx as f64) as f32;
            let a = input.get(src_idx).copied().unwrap_or(0.0);
            let b = input.get(src_idx + 1).copied().unwrap_or(a);
            a + (b - a) * frac
        })
        .collect())
}

/// Convert mono f32 samples to i16 PCM.
pub fn f32_to_i16(samples: &[f32]) -> Vec<i16> {
    samples
        .iter()
        .map(|&s| {
            if s <= -1.0 {
                i16::MIN
            } else if s >= 1.0 {
                i16::MAX
            } else {
                (s * i16::MAX as f32).round() as i16
            }
        })
        .collect()
}

/// Convert mono i16 PCM to f32.
pub fn i16_to_f32(samples: &[i16]) -> Vec<f32> {
    samples
        .iter()
        .map(|&s| (s as f32 / 32768.0).clamp(-1.0, 1.0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_stereo_averages_channels() {
        let stereo: Vec<i16> = vec![100, 200, 300, 400];
        let mono = merge_to_mono(&stereo, 2).unwrap();
        assert_eq!(mono, vec![150, 350]);
    }

    #[test]
    fn merge_mono_passthrough() {
        let input: Vec<i16> = vec![10, 20, 30];
        assert_eq!(merge_to_mono(&input, 1).unwrap(), input);
    }

    #[test]
    fn resample_same_rate_passthrough() {
        let input = vec![0.1f32, 0.2, 0.3];
        let out = linear_resample(&input, 16000, 16000).unwrap();
        assert_eq!(out.len(), input.len());
    }

    #[test]
    fn resample_halves_length() {
        let input: Vec<f32> = (0..320).map(|i| (i as f32 * 0.01).sin()).collect();
        let out = linear_resample(&input, 32000, 16000).unwrap();
        assert_eq!(out.len(), 160);
    }

    #[test]
    fn f32_to_i16_clamps() {
        let input = vec![-1.0f32, 0.0, 1.0, 2.0, -2.0];
        let out = f32_to_i16(&input);
        assert_eq!(out[0], i16::MIN);
        assert_eq!(out[1], 0);
        assert_eq!(out[2], i16::MAX);
        assert_eq!(out[3], i16::MAX);
        assert_eq!(out[4], i16::MIN);
    }

    #[test]
    fn merge_zero_channels_returns_error() {
        let err = merge_to_mono(&[1, 2, 3], 0).unwrap_err();
        assert_eq!(err, "channels must be greater than zero");
    }

    #[test]
    fn merge_rejects_incomplete_frames() {
        let err = merge_to_mono(&[1, 2, 3], 2).unwrap_err();
        assert_eq!(err, "samples length must be divisible by channels");
    }

    #[test]
    fn resample_rejects_zero_source_rate() {
        let err = linear_resample(&[0.1, 0.2], 0, 16000).unwrap_err();
        assert_eq!(err, "source sample rate must be non-zero");
    }

    #[test]
    fn resample_rejects_zero_destination_rate() {
        let err = linear_resample(&[0.1, 0.2], 16000, 0).unwrap_err();
        assert_eq!(err, "destination sample rate must be non-zero");
    }

    #[test]
    fn pcm_conversion_preserves_full_scale_bounds() {
        let ints = vec![i16::MIN, -1, 0, 1, i16::MAX];
        let floats = i16_to_f32(&ints);

        assert_eq!(floats[0], -1.0);
        assert!(floats[1] < 0.0);
        assert_eq!(floats[2], 0.0);
        assert!(floats[3] > 0.0);
        assert!(floats[4] < 1.0);
    }
}
