use std::env;
use std::error::Error;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use rowbit_core::{export_fixture_wav, FixtureEngine, DEFAULT_EXPORT_LOOPS};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rowbit-spike: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("export") => {
            let path = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "rowbit-spike.wav".to_string());
            let summary = export_fixture_wav(&path, DEFAULT_EXPORT_LOOPS)?;
            println!(
                "exported {} loops ({} frames, {:.3} s) at {} Hz / {}-bit stereo PCM to {}",
                summary.loops,
                summary.frames,
                summary.frames as f64 / summary.sample_rate as f64,
                summary.sample_rate,
                summary.bit_depth,
                summary.path.display()
            );
            Ok(())
        }
        Some("play") => {
            let seconds = match args.get(1).map(String::as_str) {
                None => None,
                Some("--seconds") => {
                    let raw = args.get(2).ok_or("--seconds requires a value")?;
                    Some(raw.parse::<f32>()?)
                }
                Some(other) => return Err(format!("unknown play argument: {other}").into()),
            };
            play(seconds)
        }
        _ => {
            eprintln!(
                "Usage:\n  rowbit-spike play [--seconds N]\n  rowbit-spike export [path]\n\nFixture: 8 rows at 120 BPM / 4 rows per beat = 1.000 s loop, 2 channels."
            );
            Err("no valid command given".into())
        }
    }
}

fn play(seconds: Option<f32>) -> Result<(), Box<dyn Error>> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("no default audio output device")?;
    let supported = device.default_output_config()?;
    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let sample_rate = config.sample_rate.0;
    let channels = config.channels as usize;

    println!(
        "device: {} | backend: {:?} | sample rate: {} Hz | buffer config: {:?} | sample format: {:?}",
        device.name().unwrap_or_else(|_| "<unknown>".to_string()),
        host.id().name(),
        sample_rate,
        config.buffer_size,
        sample_format
    );

    let err_fn = |err| eprintln!("audio stream error: {err}");

    let stream = match sample_format {
        SampleFormat::F32 => {
            let mut engine = FixtureEngine::new(sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [f32], _| write_f32(&mut engine, data, channels),
                err_fn,
                None,
            )?
        }
        SampleFormat::I16 => {
            let mut engine = FixtureEngine::new(sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [i16], _| write_i16(&mut engine, data, channels),
                err_fn,
                None,
            )?
        }
        SampleFormat::U16 => {
            let mut engine = FixtureEngine::new(sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [u16], _| write_u16(&mut engine, data, channels),
                err_fn,
                None,
            )?
        }
        other => {
            return Err(format!("unsupported device sample format in spike: {other:?}").into());
        }
    };

    stream.play()?;
    println!("playing fixture loop (Ctrl+C to stop)...");

    match seconds {
        Some(seconds) => thread::sleep(Duration::from_secs_f32(seconds.max(0.0))),
        None => loop {
            thread::sleep(Duration::from_secs(3600));
        },
    }

    Ok(())
}

fn for_each_frame<T>(
    engine: &mut FixtureEngine,
    data: &mut [T],
    channels: usize,
    mut write: impl FnMut(&mut T, f32),
) {
    if channels == 0 {
        return;
    }
    for frame in data.chunks_mut(channels) {
        let [left, right] = engine.next_frame();
        if channels == 1 {
            write(&mut frame[0], 0.5 * (left + right));
        } else {
            write(&mut frame[0], left);
            write(&mut frame[1], right);
            for spare in &mut frame[2..] {
                write(spare, 0.0);
            }
        }
    }
}

fn write_f32(engine: &mut FixtureEngine, data: &mut [f32], channels: usize) {
    for_each_frame(engine, data, channels, |slot, sample| *slot = sample);
}

fn write_i16(engine: &mut FixtureEngine, data: &mut [i16], channels: usize) {
    for_each_frame(engine, data, channels, |slot, sample| {
        *slot = (sample.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
    });
}

fn write_u16(engine: &mut FixtureEngine, data: &mut [u16], channels: usize) {
    for_each_frame(engine, data, channels, |slot, sample| {
        *slot = ((sample.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32).round() as u16;
    });
}
