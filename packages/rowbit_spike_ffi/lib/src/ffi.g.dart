// FFI bindings for the RB-001 Rust spike library.
// The library is built and bundled by native_toolchain_rust via hook/build.dart.
import 'dart:ffi' as ffi;

@ffi.Native<ffi.Int32 Function()>()
external int rowbit_spike_start();

@ffi.Native<ffi.Int32 Function()>()
external int rowbit_spike_stop();

@ffi.Native<ffi.Int32 Function(ffi.Pointer<ffi.Char>)>()
external int rowbit_spike_export_wav(ffi.Pointer<ffi.Char> path);

@ffi.Native<ffi.Pointer<ffi.Char> Function()>()
external ffi.Pointer<ffi.Char> rowbit_spike_status_json();

@ffi.Native<ffi.Void Function(ffi.Pointer<ffi.Char>)>()
external void rowbit_spike_free_string(ffi.Pointer<ffi.Char> ptr);
