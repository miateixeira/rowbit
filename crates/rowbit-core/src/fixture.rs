//! Fixed proof fixture for RB-001.
//!
//! 8 rows at 120 BPM with 4 rows per beat = exactly 1.000 second per loop.
//! Channel 1: generated one-shot kick on rows 1 and 5, centered.
//! Channel 2: placeholder synth tone on rows 1, 3, 5, 7 (A3, C#4, E4, D4),
//! panned 30% left. This is intentionally not the production retro-flex synth.

pub const BPM: f64 = 120.0;
pub const ROWS_PER_BEAT: u32 = 4;
pub const LOOP_ROWS: u32 = 8;
pub const ROW_SECONDS: f64 = 60.0 / (BPM * (ROWS_PER_BEAT as f64));
pub const LOOP_SECONDS: f64 = ROW_SECONDS * (LOOP_ROWS as f64);

pub const TONE_PAN: f32 = -0.3;
pub const TONE_DURATION_SECS: f64 = 0.24;
pub const TONE_ATTACK_SECS: f64 = 0.005;
pub const TONE_DECAY_TAU_SECS: f64 = 0.055;
pub const TONE_LEVEL: f64 = 0.35;

pub const KICK_DURATION_SECS: f64 = 0.24;
pub const KICK_LEVEL: f64 = 0.70;

pub const TONE_A3_HZ: f32 = 220.00;
pub const TONE_CS4_HZ: f32 = 277.18;
pub const TONE_E4_HZ: f32 = 329.63;
pub const TONE_D4_HZ: f32 = 293.66;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FixtureEventKind {
    Kick,
    Tone { freq_hz: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixtureEvent {
    /// Zero-based row within the loop.
    pub row: u32,
    pub kind: FixtureEventKind,
}

/// All events in the fixed proof fixture. Rows are zero-based internally;
/// the ticket describes them one-based as rows 1, 3, 5, 7.
pub const FIXTURE_EVENTS: [FixtureEvent; 6] = [
    FixtureEvent {
        row: 0,
        kind: FixtureEventKind::Kick,
    },
    FixtureEvent {
        row: 0,
        kind: FixtureEventKind::Tone {
            freq_hz: TONE_A3_HZ,
        },
    },
    FixtureEvent {
        row: 2,
        kind: FixtureEventKind::Tone {
            freq_hz: TONE_CS4_HZ,
        },
    },
    FixtureEvent {
        row: 4,
        kind: FixtureEventKind::Kick,
    },
    FixtureEvent {
        row: 4,
        kind: FixtureEventKind::Tone {
            freq_hz: TONE_E4_HZ,
        },
    },
    FixtureEvent {
        row: 6,
        kind: FixtureEventKind::Tone {
            freq_hz: TONE_D4_HZ,
        },
    },
];

/// Event row converted to its frame offset at the given sample rate.
pub fn event_start_frame(row: u32, sample_rate: u32) -> u64 {
    ((row as f64) * ROW_SECONDS * (sample_rate as f64)).round() as u64
}
