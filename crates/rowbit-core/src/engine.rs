use std::f64::consts::FRAC_PI_4;

use crate::fixture::{
    event_start_frame, FixtureEventKind, FIXTURE_EVENTS, KICK_DURATION_SECS, KICK_LEVEL,
    LOOP_SECONDS, TONE_ATTACK_SECS, TONE_DECAY_TAU_SECS, TONE_DURATION_SECS, TONE_LEVEL, TONE_PAN,
};

/// Sample rate for offline export in the RB-001 spike.
pub const OFFLINE_SAMPLE_RATE: u32 = 48_000;

#[derive(Clone, Copy, Debug)]
struct ScheduledEvent {
    start_frame: u64,
    end_frame: u64,
    kind: FixtureEventKind,
    gain_left: f64,
    gain_right: f64,
}

/// Deterministic, real-time-safe renderer for the fixed RB-001 proof fixture.
#[derive(Clone)]
pub struct FixtureEngine {
    sample_rate: u32,
    frame_in_loop: u64,
    loop_frames: u64,
    kick_sample: Vec<f32>,
    events: Vec<ScheduledEvent>,
}

impl FixtureEngine {
    pub fn new(sample_rate: u32) -> Self {
        assert!(sample_rate > 0, "sample rate must be non-zero");

        let loop_frames = (LOOP_SECONDS * (sample_rate as f64)).round() as u64;
        let kick_frames = (KICK_DURATION_SECS * (sample_rate as f64)).round() as usize;
        let tone_frames = (TONE_DURATION_SECS * (sample_rate as f64)).round() as usize;

        let kick_sample = make_kick_sample(sample_rate, kick_frames);

        let events = FIXTURE_EVENTS
            .iter()
            .map(|event| {
                let start_frame = event_start_frame(event.row, sample_rate);
                let duration_frames = match event.kind {
                    FixtureEventKind::Kick => kick_frames,
                    FixtureEventKind::Tone { .. } => tone_frames,
                };
                let end_frame = start_frame + duration_frames as u64;
                assert!(
                    end_frame <= loop_frames,
                    "fixture event must not cross the loop boundary"
                );
                let pan = match event.kind {
                    FixtureEventKind::Kick => 0.0,
                    FixtureEventKind::Tone { .. } => TONE_PAN,
                };
                let angle = ((pan as f64) + 1.0) * FRAC_PI_4;
                ScheduledEvent {
                    start_frame,
                    end_frame,
                    kind: event.kind,
                    gain_left: angle.cos(),
                    gain_right: angle.sin(),
                }
            })
            .collect();

        Self {
            sample_rate,
            frame_in_loop: 0,
            loop_frames,
            kick_sample,
            events,
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn loop_frames(&self) -> u64 {
        self.loop_frames
    }

    pub fn frame_in_loop(&self) -> u64 {
        self.frame_in_loop
    }

    /// Reset playback to the start of the loop.
    pub fn reset(&mut self) {
        self.frame_in_loop = 0;
    }

    /// Render the next stereo frame. Allocation-free and deterministic.
    pub fn next_frame(&mut self) -> [f32; 2] {
        let pos = self.frame_in_loop;
        let mut left = 0.0_f64;
        let mut right = 0.0_f64;

        for event in &self.events {
            if pos < event.start_frame || pos >= event.end_frame {
                continue;
            }
            let offset = (pos - event.start_frame) as usize;
            let sample = match event.kind {
                FixtureEventKind::Kick => self.kick_sample[offset] as f64,
                FixtureEventKind::Tone { freq_hz } => {
                    tone_sample(self.sample_rate, offset, freq_hz) as f64
                }
            };
            left += sample * event.gain_left;
            right += sample * event.gain_right;
        }

        self.frame_in_loop += 1;
        if self.frame_in_loop >= self.loop_frames {
            self.frame_in_loop = 0;
        }

        [left as f32, right as f32]
    }

    /// Fill an interleaved stereo buffer with `frames * 2` values.
    pub fn render_interleaved_stereo(&mut self, out: &mut [f32]) {
        debug_assert!(out.len().is_multiple_of(2));
        for frame in out.as_chunks_mut::<2>().0 {
            let [left, right] = self.next_frame();
            frame[0] = left;
            frame[1] = right;
        }
    }
}

fn make_kick_sample(sample_rate: u32, frames: usize) -> Vec<f32> {
    let duration = frames as f64 / sample_rate as f64;
    let f_start = 150.0_f64;
    let f_end = 45.0_f64;
    let pitch_tau = 0.045_f64;
    let amp_decay = 18.0_f64;
    let fade_secs = 0.005_f64;

    (0..frames)
        .map(|i| {
            let t = i as f64 / sample_rate as f64;
            // Phase is the integral of the exponentially falling pitch from f_start to f_end.
            let phase = 2.0
                * std::f64::consts::PI
                * (f_end * t + (f_start - f_end) * pitch_tau * (1.0 - (-t / pitch_tau).exp()));
            let fade = ((duration - t) / fade_secs).clamp(0.0, 1.0);
            let sample = (-t * amp_decay).exp() * fade * phase.sin() * KICK_LEVEL;
            sample as f32
        })
        .collect()
}

fn tone_sample(sample_rate: u32, offset: usize, freq_hz: f32) -> f32 {
    let sr = sample_rate as f64;
    let t = offset as f64 / sr;
    let duration = TONE_DURATION_SECS;
    let attack = (t / TONE_ATTACK_SECS).clamp(0.0, 1.0);
    let decay = (-t / TONE_DECAY_TAU_SECS).exp();
    let fade_out = 0.008_f64;
    let fade = ((duration - t) / fade_out).clamp(0.0, 1.0);
    let phase = 2.0 * std::f64::consts::PI * (freq_hz as f64) * t;
    (phase.sin() * attack * decay * fade * TONE_LEVEL) as f32
}
