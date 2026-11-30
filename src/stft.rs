//! Short-time Fourier transform (STFT) with a Hann window, backed by `rustfft`.
//!
//! `stft()` slices a real input signal into overlapping frames, applies a
//! periodic Hann window to each frame, runs a real FFT, and returns the
//! one-sided magnitude spectrogram as `frames[time][freq]`.

use rustfft::{num_complex::Complex, FftPlanner};

/// Periodic (DFT-form) Hann window of length `n`.
///
/// `w[i] = 0.5 * (1 - cos(2*pi*i / n))`. The periodic form (denominator `n`,
/// not `n-1`) is the COLA-ready convention used for overlap-add STFTs.
pub fn hann_window(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos()) as f32)
        .collect()
}

/// Compute the magnitude spectrogram of `signal`.
///
/// * `signal` — the real input samples.
/// * `frame_size` — number of samples per frame (also the FFT size).
/// * `hop` — number of samples the window advances between frames.
///
/// Returns `frames[t][f]`: the magnitude at time frame `t`, frequency bin `f`.
/// Only the one-sided spectrum (`frame_size / 2 + 1` bins) is returned.
pub fn stft(signal: &[f32], frame_size: usize, hop: usize) -> Vec<Vec<f32>> {
    assert!(frame_size > 0, "frame_size must be > 0");
    assert!(hop > 0, "hop must be > 0");

    let window = hann_window(frame_size);
    let bins = frame_size / 2 + 1;

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(frame_size);

    let mut frames = Vec::new();
    if signal.len() < frame_size {
        return frames;
    }

    let mut start = 0;
    while start + frame_size <= signal.len() {
        // Window the frame into a complex buffer.
        let mut buffer: Vec<Complex<f32>> = (0..frame_size)
            .map(|i| Complex::new(signal[start + i] * window[i], 0.0))
            .collect();

        fft.process(&mut buffer);

        // One-sided magnitude spectrum.
        let frame: Vec<f32> = buffer[..bins].iter().map(|c| c.norm()).collect();
        frames.push(frame);

        start += hop;
    }

    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hann_window_is_periodic() {
        let w = hann_window(8);
        assert!((w[0] - 0.0).abs() < 1e-6);
        // Periodic Hann peaks at the midpoint.
        assert!((w[4] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn sine_peaks_at_its_bin() {
        let n = 1024;
        let freq_bin = 64usize;
        let signal: Vec<f32> = (0..n)
            .map(|i| ((2.0 * std::f64::consts::PI * freq_bin as f64 * i as f64 / n as f64).sin()) as f32)
            .collect();

        let spec = stft(&signal, n, n);
        assert_eq!(spec.len(), 1);
        let frame = &spec[0];

        // The peak bin should be the sine's bin.
        let peak = frame
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .unwrap()
            .0;
        assert_eq!(peak, freq_bin);
    }

    #[test]
    fn measures_440hz_within_one_bin() {
        let sample_rate = 44100.0;
        let n = 4096;
        let target = 440.0f64;
        let signal: Vec<f32> = (0..n)
            .map(|i| (2.0 * std::f64::consts::PI * target * i as f64 / sample_rate).sin() as f32)
            .collect();

        let spec = stft(&signal, n, n);
        let frame = &spec[0];
        let peak = frame
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .unwrap()
            .0;

        let bin_hz = peak as f64 * sample_rate / n as f64;
        assert!(
            (bin_hz - target).abs() <= sample_rate / n as f64,
            "measured {bin_hz} Hz, expected ~{target} Hz"
        );
    }

    #[test]
    fn frames_advance_with_hop() {
        let n = 1024;
        let hop = 256;
        let signal = vec![0.0f32; n * 2];
        let spec = stft(&signal, n, hop);
        // (2n - n)/hop + 1 frames = n/hop + 1.
        assert_eq!(spec.len(), n / hop + 1);
    }
}