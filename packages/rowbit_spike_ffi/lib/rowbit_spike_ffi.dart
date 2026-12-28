library rowbit_spike_ffi;

import 'dart:convert';
import 'dart:ffi' as ffi;

import 'package:ffi/ffi.dart';

import 'src/ffi.g.dart' as bindings;

/// Status snapshot returned by the Rust spike engine.
class RowbitSpikeStatus {
  const RowbitSpikeStatus({
    required this.playing,
    required this.backend,
    required this.device,
    required this.sampleRate,
    required this.channels,
    required this.sampleFormat,
    required this.callbackFramesLast,
    required this.callbackFramesMin,
    required this.callbackFramesMax,
    required this.callbacks,
    required this.callbackErrors,
    required this.lastError,
    required this.loopSeconds,
    required this.bpm,
    required this.rowsPerBeat,
  });

  factory RowbitSpikeStatus.fromJson(Map<String, dynamic> json) {
    return RowbitSpikeStatus(
      playing: json['playing'] as bool? ?? false,
      backend: json['backend'] as String? ?? '',
      device: json['device'] as String? ?? '',
      sampleRate: (json['sample_rate'] as num?)?.toInt() ?? 0,
      channels: (json['channels'] as num?)?.toInt() ?? 0,
      sampleFormat: json['sample_format'] as String? ?? '',
      callbackFramesLast: (json['callback_frames_last'] as num?)?.toInt() ?? 0,
      callbackFramesMin: (json['callback_frames_min'] as num?)?.toInt() ?? 0,
      callbackFramesMax: (json['callback_frames_max'] as num?)?.toInt() ?? 0,
      callbacks: (json['callbacks'] as num?)?.toInt() ?? 0,
      callbackErrors: (json['callback_errors'] as num?)?.toInt() ?? 0,
      lastError: json['last_error'] as String? ?? '',
      loopSeconds: (json['loop_seconds'] as num?)?.toDouble() ?? 1.0,
      bpm: (json['bpm'] as num?)?.toDouble() ?? 120.0,
      rowsPerBeat: (json['rows_per_beat'] as num?)?.toInt() ?? 4,
    );
  }

  final bool playing;
  final String backend;
  final String device;
  final int sampleRate;
  final int channels;
  final String sampleFormat;
  final int callbackFramesLast;
  final int callbackFramesMin;
  final int callbackFramesMax;
  final int callbacks;
  final int callbackErrors;
  final String lastError;
  final double loopSeconds;
  final double bpm;
  final int rowsPerBeat;

  double get lastCallbackMs => sampleRate == 0
      ? 0
      : callbackFramesLast / sampleRate * 1000.0;

  double get minCallbackMs =>
      sampleRate == 0 ? 0 : callbackFramesMin / sampleRate * 1000.0;

  double get maxCallbackMs =>
      sampleRate == 0 ? 0 : callbackFramesMax / sampleRate * 1000.0;
}

/// Dart facade over the RB-001 Rust engine.
class RowbitSpike {
  RowbitSpike();

  bool start() => bindings.rowbit_spike_start() == 0;

  bool stop() => bindings.rowbit_spike_stop() == 0;

  String _statusJson() {
    final pointer = bindings.rowbit_spike_status_json();
    if (pointer == ffi.nullptr) {
      throw StateError('Rust engine returned a null status pointer');
    }
    try {
      return pointer.cast<Utf8>().toDartString();
    } finally {
      bindings.rowbit_spike_free_string(pointer);
    }
  }

  RowbitSpikeStatus status() {
    final decoded = jsonDecode(_statusJson());
    return RowbitSpikeStatus.fromJson(decoded as Map<String, dynamic>);
  }

  /// Renders 4 loops at 48 kHz / 24-bit stereo WAV at [path].
  /// Throws [StateError] with the engine's last error if export fails.
  void exportWav(String path) {
    final pathPtr = path.toNativeUtf8(allocator: calloc).cast<ffi.Char>();
    try {
      final code = bindings.rowbit_spike_export_wav(pathPtr);
      if (code != 0) {
        final error = status().lastError;
        throw StateError(error.isEmpty ? 'WAV export failed' : error);
      }
    } finally {
      calloc.free(pathPtr);
    }
  }
}
