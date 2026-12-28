import 'dart:io';

import 'package:crypto/crypto.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:path_provider/path_provider.dart';
import 'package:rowbit_app/main.dart' as app;
import 'package:rowbit_spike_ffi/rowbit_spike_ffi.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('RB-001: play, stop, and export the fixed fixture', (
    tester,
  ) async {
    await tester.pumpWidget(const app.RowbitSpikeApp());
    await tester.pumpAndSettle();

    expect(find.text('Rowbit Spike · RB-001'), findsOneWidget);
    expect(find.text('Fixed proof fixture'), findsOneWidget);
    expect(find.text('Stopped'), findsOneWidget);

    final spike = RowbitSpike();

    // Start playback through the UI and let real audio callbacks run.
    await tester.tap(find.text('Play'));
    await tester.pump();
    await tester.runAsync(() async {
      await Future<void>.delayed(const Duration(milliseconds: 1500));
    });
    await tester.pump();

    final playing = spike.status();
    expect(playing.playing, isTrue);
    expect(playing.callbacks, greaterThan(0));
    expect(playing.sampleRate, greaterThan(0));
    expect(playing.channels, greaterThan(0));
    expect(playing.callbackErrors, 0);
    expect(playing.callbackFramesLast, greaterThan(0));
    expect(find.text('Playing'), findsOneWidget);

    // Stop through the UI and verify the state changes.
    await tester.tap(find.text('Stop'));
    await tester.pump();
    await tester.runAsync(() async {
      await Future<void>.delayed(const Duration(milliseconds: 200));
    });
    final stopped = spike.status();
    expect(stopped.playing, isFalse);
    expect(find.text('Stopped'), findsOneWidget);

    // Export through the UI and verify a valid-sized WAV landed on disk.
    final exportDirectory = Platform.isAndroid
        ? await getExternalStorageDirectory()
        : await getApplicationDocumentsDirectory();
    expect(exportDirectory, isNotNull);
    final expected = File(
      '${exportDirectory!.path}${Platform.pathSeparator}rowbit-spike.wav',
    );
    if (expected.existsSync()) {
      expected.deleteSync();
    }

    await tester.tap(find.text('Export WAV'));
    await tester.pump();
    await tester.runAsync(() async {
      await Future<void>.delayed(const Duration(milliseconds: 800));
    });
    await tester.pump();

    expect(expected.existsSync(), isTrue);
    // 44-byte header + 4 loops * 48,000 frames * 2 channels * 3 bytes.
    expect(expected.lengthSync(), 44 + 4 * 48000 * 6);
    expect(find.textContaining('Exported 4 loops'), findsOneWidget);
    final wavBytes = expected.readAsBytesSync();
    final wavHash = sha256.convert(wavBytes);

    // ignore: avoid_print
    print(
      'RB-001_TEST_RESULT '
      'backend=${playing.backend} '
      'device=${playing.device} '
      'rate=${playing.sampleRate} '
      'channels=${playing.channels} '
      'format=${playing.sampleFormat} '
      'framesLast=${playing.callbackFramesLast} '
      'framesMin=${playing.callbackFramesMin} '
      'framesMax=${playing.callbackFramesMax} '
      'lastMs=${playing.lastCallbackMs.toStringAsFixed(3)} '
      'callbacks=${playing.callbacks} '
      'errors=${playing.callbackErrors} '
      'sha256=$wavHash '
      'wav=${expected.path}',
    );
  });
}
