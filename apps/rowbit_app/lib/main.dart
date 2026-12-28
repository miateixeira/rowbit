import 'dart:async';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:path_provider/path_provider.dart';
import 'package:rowbit_spike_ffi/rowbit_spike_ffi.dart';

void main() {
  runApp(const RowbitSpikeApp());
}

class RowbitSpikeApp extends StatelessWidget {
  const RowbitSpikeApp({super.key});

  @override
  Widget build(BuildContext context) {
    const seed = Color(0xFF59D999);
    return MaterialApp(
      title: 'Rowbit Spike (RB-001)',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        brightness: Brightness.dark,
        colorScheme: ColorScheme.fromSeed(
          seedColor: seed,
          brightness: Brightness.dark,
        ),
        useMaterial3: true,
      ),
      home: const SpikeHomePage(),
    );
  }
}

class SpikeHomePage extends StatefulWidget {
  const SpikeHomePage({super.key});

  @override
  State<SpikeHomePage> createState() => _SpikeHomePageState();
}

class _SpikeHomePageState extends State<SpikeHomePage>
    with WidgetsBindingObserver {
  static const MethodChannel _lifecycleChannel = MethodChannel(
    'rowbit_spike/lifecycle',
  );

  final RowbitSpike _spike = RowbitSpike();

  RowbitSpikeStatus? _status;
  Timer? _statusTimer;
  bool _exporting = false;
  String? _uiError;
  String? _exportMessage;
  String? _exportedPath;
  int? _exportedBytes;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _refreshStatus();
    _statusTimer = Timer.periodic(
      const Duration(milliseconds: 250),
      (_) => _refreshStatus(),
    );
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    _statusTimer?.cancel();
    _spike.stop();
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    // Spike lifecycle guard: do not keep an unmanaged audio stream running
    // when Android backgrounds or locks the app. Production focus handling
    // and resume behavior will be designed from the spike findings.
    if (Platform.isAndroid &&
        (state == AppLifecycleState.paused ||
            state == AppLifecycleState.hidden ||
            state == AppLifecycleState.detached)) {
      _spike.stop();
      _refreshStatus();
    }
  }

  void _refreshStatus() {
    try {
      final status = _spike.status();
      if (!mounted) return;
      setState(() {
        _status = status;
        _uiError = null;
      });
    } catch (error) {
      if (!mounted) return;
      setState(() => _uiError = 'Status error: $error');
    }
  }

  Future<void> _startPlayback() async {
    if (Platform.isAndroid) {
      try {
        final granted = await _lifecycleChannel.invokeMethod<bool>(
          'requestAudioFocus',
        );
        if (granted == false) {
          if (!mounted) return;
          setState(() => _uiError = 'Android denied audio focus.');
          return;
        }
      } on PlatformException catch (error) {
        if (!mounted) return;
        setState(() => _uiError = 'Audio focus request failed: $error');
        return;
      }
    }

    final ok = _spike.start();
    final status = _spike.status();
    if (!mounted) return;
    setState(() {
      _status = status;
      _uiError = ok
          ? null
          : (status.lastError.isEmpty
              ? 'Could not start audio playback.'
              : status.lastError);
    });
  }

  void _stopPlayback() {
    _spike.stop();
    if (Platform.isAndroid) {
      unawaited(_abandonAudioFocus());
    }
    _refreshStatus();
  }

  Future<void> _abandonAudioFocus() async {
    try {
      await _lifecycleChannel.invokeMethod<void>('abandonAudioFocus');
    } on PlatformException {
      // Best-effort cleanup; nothing useful to show the user here.
    }
  }

  Future<void> _exportWav() async {
    setState(() {
      _exporting = true;
      _exportMessage = null;
      _uiError = null;
    });

    try {
      final directory = Platform.isAndroid
          ? await getExternalStorageDirectory()
          : await getApplicationDocumentsDirectory();
      if (directory == null) {
        throw StateError('No export directory is available on this device.');
      }

      final path =
          '${directory.path}${Platform.pathSeparator}rowbit-spike.wav';
      _spike.exportWav(path);
      final bytes = await File(path).length();

      if (!mounted) return;
      setState(() {
        _exportedPath = path;
        _exportedBytes = bytes;
        _exportMessage =
            'Exported 4 loops (4.000 s) at 48 kHz / 24-bit stereo PCM.';
      });
    } catch (error) {
      if (!mounted) return;
      setState(() => _uiError = 'Export failed: $error');
    } finally {
      if (mounted) {
        setState(() => _exporting = false);
      }
      _refreshStatus();
    }
  }

  @override
  Widget build(BuildContext context) {
    final status = _status;
    final playing = status?.playing ?? false;

    return Scaffold(
      appBar: AppBar(
        title: const Text('Rowbit Spike · RB-001'),
        actions: [
          Padding(
            padding: const EdgeInsets.only(right: 16),
            child: _PlaybackChip(playing: playing),
          ),
        ],
      ),
      body: SafeArea(
        child: LayoutBuilder(
          builder: (context, constraints) {
            final wide = constraints.maxWidth >= 820;
            final controls = _ControlsPanel(
              playing: playing,
              exporting: _exporting,
              exportMessage: _exportMessage,
              exportedPath: _exportedPath,
              exportedBytes: _exportedBytes,
              uiError: _uiError,
              onStart: _startPlayback,
              onStop: _stopPlayback,
              onExport: _exporting ? null : _exportWav,
            );
            final telemetry = _TelemetryPanel(status: status);

            return SingleChildScrollView(
              padding: const EdgeInsets.all(20),
              child: Center(
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 1180),
                  child: wide
                      ? Row(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Expanded(flex: 5, child: controls),
                            const SizedBox(width: 16),
                            Expanded(flex: 6, child: telemetry),
                          ],
                        )
                      : Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            controls,
                            const SizedBox(height: 16),
                            telemetry,
                          ],
                        ),
                ),
              ),
            );
          },
        ),
      ),
    );
  }
}

class _PlaybackChip extends StatelessWidget {
  const _PlaybackChip({required this.playing});

  final bool playing;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Chip(
      avatar: Icon(
        playing ? Icons.graphic_eq_rounded : Icons.stop_circle_outlined,
        size: 18,
        color: playing ? scheme.primary : scheme.onSurfaceVariant,
      ),
      label: Text(playing ? 'Playing' : 'Stopped'),
      visualDensity: VisualDensity.compact,
    );
  }
}

class _ControlsPanel extends StatelessWidget {
  const _ControlsPanel({
    required this.playing,
    required this.exporting,
    required this.exportMessage,
    required this.exportedPath,
    required this.exportedBytes,
    required this.uiError,
    required this.onStart,
    required this.onStop,
    required this.onExport,
  });

  final bool playing;
  final bool exporting;
  final String? exportMessage;
  final String? exportedPath;
  final int? exportedBytes;
  final String? uiError;
  final VoidCallback onStart;
  final VoidCallback onStop;
  final VoidCallback? onExport;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Fixed proof fixture', style: theme.textTheme.titleLarge),
            const SizedBox(height: 8),
            const Text(
              '8 rows at 120 BPM with 4 rows per beat = a 1.000 s loop. '
              'Channel 1 plays a generated kick on rows 1 and 5, centered. '
              'Channel 2 plays placeholder tones A3, C#4, E4, D4 on rows '
              '1, 3, 5, 7, panned 30% left. The same Rust renderer drives '
              'live audio and the 48 kHz / 24-bit WAV export.',
            ),
            const SizedBox(height: 14),
            const Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                Chip(label: Text('8 rows')),
                Chip(label: Text('120 BPM')),
                Chip(label: Text('4 rows / beat')),
                Chip(label: Text('2 channels')),
                Chip(label: Text('1.000 s loop')),
              ],
            ),
            const SizedBox(height: 20),
            Wrap(
              spacing: 12,
              runSpacing: 12,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                FilledButton.icon(
                  onPressed: playing ? null : onStart,
                  icon: const Icon(Icons.play_arrow_rounded),
                  label: const Text('Play'),
                ),
                OutlinedButton.icon(
                  onPressed: playing ? onStop : null,
                  icon: const Icon(Icons.stop_rounded),
                  label: const Text('Stop'),
                ),
                OutlinedButton.icon(
                  onPressed: onExport,
                  icon: const Icon(Icons.file_download_outlined),
                  label: const Text('Export WAV'),
                ),
                if (exporting)
                  const SizedBox(
                    width: 18,
                    height: 18,
                    child: CircularProgressIndicator(strokeWidth: 2),
                  ),
              ],
            ),
            if (uiError != null) ...[
              const SizedBox(height: 16),
              _NoticeBox(
                icon: Icons.error_outline,
                color: scheme.errorContainer,
                foreground: scheme.onErrorContainer,
                text: uiError!,
              ),
            ],
            if (exportMessage != null) ...[
              const SizedBox(height: 16),
              _NoticeBox(
                icon: Icons.check_circle_outline,
                color: scheme.primaryContainer,
                foreground: scheme.onPrimaryContainer,
                text: [
                  exportMessage!,
                  if (exportedBytes != null)
                    '${exportedPath!} (${_formatBytes(exportedBytes!)})',
                ].join('\n'),
                selectable: true,
              ),
            ],
            if (exportMessage == null && exportedPath != null) ...[
              const SizedBox(height: 12),
              SelectableText(
                exportedPath!,
                style: theme.textTheme.bodySmall,
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _NoticeBox extends StatelessWidget {
  const _NoticeBox({
    required this.icon,
    required this.color,
    required this.foreground,
    required this.text,
    this.selectable = false,
  });

  final IconData icon;
  final Color color;
  final Color foreground;
  final String text;
  final bool selectable;

  @override
  Widget build(BuildContext context) {
    final style = Theme.of(context).textTheme.bodyMedium?.copyWith(
          color: foreground,
        );
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: color,
        borderRadius: BorderRadius.circular(12),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: 20, color: foreground),
          const SizedBox(width: 10),
          Expanded(
            child: selectable
                ? SelectableText(text, style: style)
                : Text(text, style: style),
          ),
        ],
      ),
    );
  }
}

class _TelemetryPanel extends StatelessWidget {
  const _TelemetryPanel({required this.status});

  final RowbitSpikeStatus? status;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final s = status;

    return Card(
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Live telemetry', style: theme.textTheme.titleLarge),
            const SizedBox(height: 8),
            Text(
              'Reported by the Rust engine while the loop is running.',
              style: theme.textTheme.bodySmall?.copyWith(
                color: scheme.onSurfaceVariant,
              ),
            ),
            const SizedBox(height: 14),
            if (s == null)
              const Text('Waiting for engine status…')
            else ...[
              _MetricRow(
                label: 'Audio backend',
                value: s.backend.isEmpty ? '—' : s.backend,
              ),
              _MetricRow(
                label: 'Output device',
                value: s.device.isEmpty ? '—' : s.device,
              ),
              _MetricRow(
                label: 'Device sample rate',
                value: s.sampleRate == 0 ? '—' : '${s.sampleRate} Hz',
              ),
              _MetricRow(
                label: 'Channels / format',
                value: s.channels == 0
                    ? '—'
                    : '${s.channels} ch · ${s.sampleFormat}',
              ),
              _MetricRow(
                label: 'Callback buffer (last)',
                value: s.callbackFramesLast == 0
                    ? '—'
                    : '${s.callbackFramesLast} frames · '
                        '${s.lastCallbackMs.toStringAsFixed(2)} ms',
              ),
              _MetricRow(
                label: 'Callback buffer (min–max)',
                value: s.callbackFramesLast == 0
                    ? '—'
                    : '${s.callbackFramesMin}–${s.callbackFramesMax} frames · '
                        '${s.minCallbackMs.toStringAsFixed(2)}–'
                        '${s.maxCallbackMs.toStringAsFixed(2)} ms',
              ),
              _MetricRow(
                label: 'Callbacks / errors',
                value: '${s.callbacks} / ${s.callbackErrors}',
              ),
              _MetricRow(
                label: 'Fixture',
                value: '${s.loopSeconds.toStringAsFixed(3)} s loop · '
                    '${s.bpm.toStringAsFixed(0)} BPM · '
                    '${s.rowsPerBeat} rows/beat',
              ),
              if (s.lastError.isNotEmpty) ...[
                const SizedBox(height: 12),
                _NoticeBox(
                  icon: Icons.warning_amber_rounded,
                  color: scheme.errorContainer,
                  foreground: scheme.onErrorContainer,
                  text: s.lastError,
                  selectable: true,
                ),
              ],
            ],
            const SizedBox(height: 12),
            Text(
              'Note: “callback buffer” is the frame count per audio callback, '
              'not a full round-trip latency measurement. Buffer duration is '
              'frames ÷ sample rate.',
              style: theme.textTheme.bodySmall?.copyWith(
                color: scheme.onSurfaceVariant,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _MetricRow extends StatelessWidget {
  const _MetricRow({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 5),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            flex: 4,
            child: Text(
              label,
              style: theme.textTheme.bodyMedium?.copyWith(
                color: theme.colorScheme.onSurfaceVariant,
              ),
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            flex: 6,
            child: SelectableText(
              value,
              style: theme.textTheme.bodyMedium?.copyWith(
                fontWeight: FontWeight.w600,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

String _formatBytes(int bytes) {
  if (bytes >= 1024 * 1024) {
    return '${(bytes / (1024 * 1024)).toStringAsFixed(2)} MiB';
  }
  if (bytes >= 1024) {
    return '${(bytes / 1024).toStringAsFixed(1)} KiB';
  }
  return '$bytes bytes';
}
