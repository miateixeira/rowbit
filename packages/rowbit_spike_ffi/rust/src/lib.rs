use std::ffi::{c_char, CStr, CString};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use rowbit_core::{
    export_fixture_wav, FixtureEngine, BPM, DEFAULT_EXPORT_LOOPS, LOOP_SECONDS, ROWS_PER_BEAT,
};
use serde::Serialize;

#[derive(Default)]
struct CallbackStats {
    callbacks: AtomicU64,
    frames_last: AtomicU64,
    frames_min: AtomicU64,
    frames_max: AtomicU64,
    errors: AtomicU64,
}

impl CallbackStats {
    fn reset(&self) {
        self.callbacks.store(0, Ordering::Relaxed);
        self.frames_last.store(0, Ordering::Relaxed);
        self.frames_min.store(u64::MAX, Ordering::Relaxed);
        self.frames_max.store(0, Ordering::Relaxed);
        self.errors.store(0, Ordering::Relaxed);
    }
}

#[derive(Clone, Default)]
struct StreamInfo {
    backend: String,
    device: String,
    sample_rate: u32,
    channels: u32,
    sample_format: String,
}

struct RuntimeState {
    stream: Option<cpal::Stream>,
    info: StreamInfo,
    stats: Arc<CallbackStats>,
    last_error: String,
}

impl Default for RuntimeState {
    fn default() -> Self {
        let stats = Arc::new(CallbackStats::default());
        stats.reset();
        Self {
            stream: None,
            info: StreamInfo::default(),
            stats,
            last_error: String::new(),
        }
    }
}

fn runtime() -> &'static Mutex<RuntimeState> {
    static RUNTIME: OnceLock<Mutex<RuntimeState>> = OnceLock::new();
    RUNTIME.get_or_init(|| Mutex::new(RuntimeState::default()))
}

fn lock_state() -> MutexGuard<'static, RuntimeState> {
    runtime()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Serialize)]
struct StatusPayload {
    playing: bool,
    backend: String,
    device: String,
    sample_rate: u32,
    channels: u32,
    sample_format: String,
    callback_frames_last: u64,
    callback_frames_min: u64,
    callback_frames_max: u64,
    callbacks: u64,
    callback_errors: u64,
    last_error: String,
    loop_seconds: f64,
    bpm: f64,
    rows_per_beat: u32,
}

fn begin_callback(stats: &CallbackStats, data_len: usize, channels: usize) {
    if channels == 0 {
        return;
    }
    let frames = (data_len / channels) as u64;
    stats.callbacks.fetch_add(1, Ordering::Relaxed);
    stats.frames_last.store(frames, Ordering::Relaxed);
    stats.frames_min.fetch_min(frames, Ordering::Relaxed);
    stats.frames_max.fetch_max(frames, Ordering::Relaxed);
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

fn build_playback(stats: &Arc<CallbackStats>) -> Result<(cpal::Stream, StreamInfo), String> {
    stats.reset();

    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "no default audio output device".to_string())?;
    let supported = device
        .default_output_config()
        .map_err(|error| format!("could not query default output config: {error}"))?;
    let sample_format = supported.sample_format();
    let mut config: cpal::StreamConfig = supported.into();
    // The spike requests one fixed low-latency callback size on both platforms
    // instead of accepting a device-chosen buffer (Android chose ~41 ms).
    config.buffer_size = cpal::BufferSize::Fixed(256);
    let sample_rate = config.sample_rate;
    let channels = config.channels as usize;
    if channels == 0 || sample_rate == 0 {
        return Err("audio device reported an invalid stream configuration".to_string());
    }

    let backend = host.id().name().to_string();
    let device_name = device
        .id()
        .map(|id| id.to_string())
        .unwrap_or_else(|_| "<unknown>".to_string());
    let info = StreamInfo {
        backend,
        device: device_name,
        sample_rate,
        channels: channels as u32,
        sample_format: format!("{sample_format:?}"),
    };

    let make_error_callback = |stats: &Arc<CallbackStats>| {
        let stats = stats.clone();
        move |_error: cpal::Error| {
            stats.errors.fetch_add(1, Ordering::Relaxed);
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => {
            let mut engine = FixtureEngine::new(sample_rate);
            let callback_stats = stats.clone();
            device
                .build_output_stream(
                    config,
                    move |data: &mut [f32], _| {
                        begin_callback(&callback_stats, data.len(), channels);
                        write_f32(&mut engine, data, channels);
                    },
                    make_error_callback(stats),
                    None,
                )
                .map_err(|error| format!("could not build F32 output stream: {error}"))?
        }
        SampleFormat::I16 => {
            let mut engine = FixtureEngine::new(sample_rate);
            let callback_stats = stats.clone();
            device
                .build_output_stream(
                    config,
                    move |data: &mut [i16], _| {
                        begin_callback(&callback_stats, data.len(), channels);
                        write_i16(&mut engine, data, channels);
                    },
                    make_error_callback(stats),
                    None,
                )
                .map_err(|error| format!("could not build I16 output stream: {error}"))?
        }
        SampleFormat::U16 => {
            let mut engine = FixtureEngine::new(sample_rate);
            let callback_stats = stats.clone();
            device
                .build_output_stream(
                    config,
                    move |data: &mut [u16], _| {
                        begin_callback(&callback_stats, data.len(), channels);
                        write_u16(&mut engine, data, channels);
                    },
                    make_error_callback(stats),
                    None,
                )
                .map_err(|error| format!("could not build U16 output stream: {error}"))?
        }
        other => {
            return Err(format!(
                "unsupported output sample format for the spike: {other:?}"
            ));
        }
    };

    stream
        .play()
        .map_err(|error| format!("could not start output stream: {error}"))?;

    Ok((stream, info))
}

/// Start looping playback of the fixed proof fixture.
/// Returns 0 on success (including when already playing), negative on error.
#[no_mangle]
pub extern "C" fn rowbit_spike_start() -> i32 {
    let mut state = lock_state();
    if state.stream.is_some() {
        return 0;
    }
    state.last_error.clear();
    let stats = state.stats.clone();
    match build_playback(&stats) {
        Ok((stream, info)) => {
            state.stream = Some(stream);
            state.info = info;
            0
        }
        Err(error) => {
            state.last_error = error;
            state.stream = None;
            state.info = StreamInfo::default();
            -1
        }
    }
}

/// Stop live playback. Retains the last status/measurements until the next start.
#[no_mangle]
pub extern "C" fn rowbit_spike_stop() -> i32 {
    let mut state = lock_state();
    state.stream = None;
    0
}

/// Export four loops at 48 kHz / 24-bit stereo WAV to the UTF-8 path.
/// Returns 0 on success, negative on error (details in status.last_error).
/// # Safety
/// `path` must be a valid, null-terminated UTF-8 C string for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn rowbit_spike_export_wav(path: *const c_char) -> i32 {
    if path.is_null() {
        lock_state().last_error = "export path is null".to_string();
        return -2;
    }
    let path_str = match unsafe { CStr::from_ptr(path) }.to_str() {
        Ok(value) => value,
        Err(_) => {
            lock_state().last_error = "export path is not valid UTF-8".to_string();
            return -2;
        }
    };
    match export_fixture_wav(Path::new(path_str), DEFAULT_EXPORT_LOOPS) {
        Ok(_) => 0,
        Err(error) => {
            lock_state().last_error = format!("WAV export failed: {error}");
            -1
        }
    }
}

/// Return a newly allocated JSON status snapshot. Free with `rowbit_spike_free_string`.
#[no_mangle]
pub extern "C" fn rowbit_spike_status_json() -> *mut c_char {
    let state = lock_state();
    let callbacks = state.stats.callbacks.load(Ordering::Relaxed);
    let frames_min = state.stats.frames_min.load(Ordering::Relaxed);
    let payload = StatusPayload {
        playing: state.stream.is_some(),
        backend: state.info.backend.clone(),
        device: state.info.device.clone(),
        sample_rate: state.info.sample_rate,
        channels: state.info.channels,
        sample_format: state.info.sample_format.clone(),
        callback_frames_last: state.stats.frames_last.load(Ordering::Relaxed),
        callback_frames_min: if callbacks == 0 || frames_min == u64::MAX {
            0
        } else {
            frames_min
        },
        callback_frames_max: state.stats.frames_max.load(Ordering::Relaxed),
        callbacks,
        callback_errors: state.stats.errors.load(Ordering::Relaxed),
        last_error: state.last_error.clone(),
        loop_seconds: LOOP_SECONDS,
        bpm: BPM,
        rows_per_beat: ROWS_PER_BEAT,
    };
    let json = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    match CString::new(json) {
        Ok(value) => value.into_raw(),
        Err(_) => CString::new("{}").expect("static JSON is valid").into_raw(),
    }
}

/// Free a string returned by `rowbit_spike_status_json`.
///
/// # Safety
/// `pointer` must be a pointer previously returned by `rowbit_spike_status_json`
/// that has not already been freed, or null.
#[no_mangle]
pub unsafe extern "C" fn rowbit_spike_free_string(pointer: *mut c_char) {
    if pointer.is_null() {
        return;
    }
    let _ = CString::from_raw(pointer);
}

/// JNI entry point used by MainActivity's audio-focus listener to stop audio
/// immediately when Android takes focus away from the app.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_example_rowbit_1app_MainActivity_nativeStopAudio(
    _env: *mut std::ffi::c_void,
    _this: *mut std::ffi::c_void,
) {
    let _ = rowbit_spike_stop();
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn JNI_OnLoad(
    vm: *mut jni::sys::JavaVM,
    _reserved: *mut std::ffi::c_void,
) -> jni::sys::jint {
    // cpal's AAudio backend needs an Android context/VM in `ndk-context`.
    // The Flutter app loads this library through Dart's native-assets loader,
    // so JNI_OnLoad runs on the Java bridge thread while the application
    // context already exists.
    static ANDROID_INIT: std::sync::Once = std::sync::Once::new();
    ANDROID_INIT.call_once(|| {
        let initialized = std::panic::catch_unwind(|| unsafe {
            let jvm = jni::JavaVM::from_raw(vm);
            let result = jvm.attach_current_thread(|env| -> jni::errors::Result<()> {
                let application = env
                    .call_static_method(
                        jni::jni_str!("android/app/ActivityThread"),
                        jni::jni_str!("currentApplication"),
                        jni::jni_sig!("()Landroid/app/Application;"),
                        &[],
                    )?
                    .l()?;
                if application.is_null() {
                    return Err(jni::errors::Error::NullPtr(
                        "ActivityThread.currentApplication() returned null",
                    ));
                }
                // Keep a global reference for the lifetime of the process; cpal
                // later constructs JObjects from this raw pointer.
                let global = env.new_global_ref(&application)?;
                let raw_context = global.as_raw();
                std::mem::forget(global);
                ndk_context::initialize_android_context(vm.cast(), raw_context.cast());
                Ok(())
            });
            result.is_ok()
        });
        let _ = initialized;
    });
    jni::sys::JNI_VERSION_1_6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_json_is_parseable_when_stopped() {
        let pointer = rowbit_spike_status_json();
        assert!(!pointer.is_null());
        let text = unsafe { CStr::from_ptr(pointer) }
            .to_str()
            .expect("valid UTF-8")
            .to_string();
        unsafe { rowbit_spike_free_string(pointer) };
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
        assert_eq!(parsed["playing"], serde_json::json!(false));
        assert_eq!(parsed["bpm"], serde_json::json!(120.0));
        assert_eq!(parsed["loop_seconds"], serde_json::json!(1.0));
    }

    #[test]
    fn export_rejects_null_and_invalid_paths() {
        assert_eq!(unsafe { rowbit_spike_export_wav(std::ptr::null()) }, -2);
        let bad = CString::new("/definitely/not/a/real/directory/rowbit.wav").expect("CString");
        assert_eq!(unsafe { rowbit_spike_export_wav(bad.as_ptr()) }, -1);
        let status = {
            let pointer = rowbit_spike_status_json();
            let text = unsafe { CStr::from_ptr(pointer) }
                .to_str()
                .expect("valid UTF-8")
                .to_string();
            unsafe { rowbit_spike_free_string(pointer) };
            serde_json::from_str::<serde_json::Value>(&text).expect("valid JSON")
        };
        assert!(status["last_error"]
            .as_str()
            .unwrap_or_default()
            .contains("WAV export failed"));
    }
}
