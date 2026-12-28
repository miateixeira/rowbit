use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use rowbit_core::wav::{encode_wav_24_stereo, WAV_HEADER_BYTES};
use rowbit_core::{export_fixture_wav, render_fixture_loops, FixtureEngine, OFFLINE_SAMPLE_RATE};

fn energy(samples: &[f32], channel: usize) -> f64 {
    samples
        .iter()
        .skip(channel)
        .step_by(2)
        .map(|&s| (s as f64) * (s as f64))
        .sum()
}

#[test]
fn loop_is_one_second_at_supported_rates() {
    for rate in [44_100, 48_000, 96_000] {
        let engine = FixtureEngine::new(rate);
        assert_eq!(engine.loop_frames(), rate as u64);
    }
}

#[test]
fn render_is_deterministic_and_bounded() {
    let a = render_fixture_loops(48_000, 2);
    let b = render_fixture_loops(48_000, 2);
    assert_eq!(a, b, "same engine input must produce identical samples");
    assert_eq!(a.len(), 2 * 2 * 48_000);
    assert!(a.iter().all(|s| s.is_finite()));
    assert!(a.iter().all(|s| s.abs() <= 1.0), "fixture must not clip");
    assert!(a.iter().any(|s| s.abs() > 0.05), "fixture must be audible");
}

#[test]
fn tone_is_panned_left_of_center() {
    let samples = render_fixture_loops(48_000, 2);
    let left = energy(&samples, 0);
    let right = energy(&samples, 1);
    assert!(
        left > right * 1.2,
        "left energy {left} should exceed right energy {right} because the tone is panned left"
    );
}

#[test]
fn loop_boundary_has_ten_ms_of_silence() {
    for rate in [44_100, 48_000] {
        let samples = render_fixture_loops(rate, 1);
        let silent_frames = (rate as usize) / 100; // 10 ms
        let start = samples.len() / 2 - silent_frames;
        for frame in &samples[start * 2..] {
            assert!(
                frame.abs() < 1e-6,
                "expected silence at the loop boundary, got {frame}"
            );
        }
    }
}

#[test]
fn fixture_events_start_at_expected_frames() {
    let mut engine = FixtureEngine::new(48_000);
    assert_eq!(engine.frame_in_loop(), 0);
    // First frame includes the start of the kick and tone: tone attack starts at zero,
    // kick sine also starts at zero, so sample 0 may be zero; the next frames must be non-zero.
    let mut samples = vec![0.0_f32; 480];
    engine.render_interleaved_stereo(&mut samples);
    assert!(samples.iter().any(|s| s.abs() > 1e-4));
}

#[test]
fn wav_encoder_writes_valid_24_bit_stereo_header() {
    let samples = [0.0_f32, 0.0, 0.5, -0.5, 1.0, -1.0];
    let bytes = encode_wav_24_stereo(48_000, &samples).expect("encode");
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(&bytes[12..16], b"fmt ");
    assert_eq!(u16::from_le_bytes([bytes[20..22][0], bytes[20..22][1]]), 1);
    assert_eq!(u16::from_le_bytes([bytes[22..24][0], bytes[22..24][1]]), 2);
    assert_eq!(
        u32::from_le_bytes([
            bytes[24..28][0],
            bytes[24..28][1],
            bytes[24..28][2],
            bytes[24..28][3]
        ]),
        48_000
    );
    assert_eq!(u16::from_le_bytes([bytes[34..36][0], bytes[34..36][1]]), 24);
    assert_eq!(bytes.len(), WAV_HEADER_BYTES + samples.len() * 3);
    assert_eq!(
        &bytes[36..40],
        b"data",
        "WAV chunk order: fmt chunk is 16 bytes, data follows"
    );
}

#[test]
fn export_writes_four_loop_48k_24bit_wav() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "rowbit-spike-test-{}-{unique}.wav",
        std::process::id()
    ));

    let summary = export_fixture_wav(&path, 4).expect("export succeeds");
    assert_eq!(summary.sample_rate, OFFLINE_SAMPLE_RATE);
    assert_eq!(summary.bit_depth, 24);
    assert_eq!(summary.loops, 4);
    assert_eq!(summary.frames, 4 * 48_000);

    let bytes = fs::read(&path).expect("read exported wav");
    assert_eq!(bytes.len(), WAV_HEADER_BYTES + 4 * 48_000 * 6);
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[36..40], b"data");
    let data_len = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]);
    assert_eq!(data_len as usize, 4 * 48_000 * 6);

    let _ = fs::remove_file(path);
}
