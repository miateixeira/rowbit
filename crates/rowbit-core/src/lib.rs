//! Rowbit shared engine — RB-001 technical spike scope only.
//!
//! This crate intentionally contains only the fixed proof fixture and the
//! offline WAV path needed to validate the stack. It is not the production
//! project model, sequencer, or instrument engine.

pub mod engine;
pub mod fixture;
pub mod wav;

use std::io;
use std::path::{Path, PathBuf};

pub use engine::{FixtureEngine, OFFLINE_SAMPLE_RATE};
pub use fixture::{
    FixtureEvent, FixtureEventKind, BPM, FIXTURE_EVENTS, KICK_DURATION_SECS, LOOP_ROWS,
    LOOP_SECONDS, ROWS_PER_BEAT, ROW_SECONDS, TONE_DURATION_SECS, TONE_PAN,
};
pub use wav::{encode_wav_24_stereo, write_wav_24_stereo, WAV_HEADER_BYTES};

/// The spike export renders four complete loops at 48 kHz, 24-bit stereo.
pub const DEFAULT_EXPORT_LOOPS: u32 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportSummary {
    pub path: PathBuf,
    pub sample_rate: u32,
    pub bit_depth: u16,
    pub loops: u32,
    pub frames: u64,
}

/// Render `loops` complete passes of the fixed proof fixture as interleaved
/// stereo samples at the requested sample rate.
pub fn render_fixture_loops(sample_rate: u32, loops: u32) -> Vec<f32> {
    let mut engine = FixtureEngine::new(sample_rate);
    let total_frames = engine.loop_frames() * loops as u64;
    let mut out = Vec::with_capacity(total_frames as usize * 2);
    for _ in 0..total_frames {
        let [left, right] = engine.next_frame();
        out.push(left);
        out.push(right);
    }
    out
}

/// Render the fixed proof fixture to 48 kHz / 24-bit stereo WAV using the same
/// engine loop as live playback.
pub fn export_fixture_wav<P: AsRef<Path>>(path: P, loops: u32) -> io::Result<ExportSummary> {
    let samples = render_fixture_loops(OFFLINE_SAMPLE_RATE, loops);
    write_wav_24_stereo(path.as_ref(), OFFLINE_SAMPLE_RATE, &samples)?;
    Ok(ExportSummary {
        path: path.as_ref().to_path_buf(),
        sample_rate: OFFLINE_SAMPLE_RATE,
        bit_depth: 24,
        loops,
        frames: samples.len() as u64 / 2,
    })
}
