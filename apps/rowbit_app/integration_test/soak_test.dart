import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:rowbit_app/main.dart' as app;
import 'package:rowbit_spike_ffi/rowbit_spike_ffi.dart';

const int _soakSeconds = int.fromEnvironment(
  'SOAK_SECONDS',
  defaultValue: 300,
);
const Duration _sampleInterval = Duration(seconds: 10);

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('RB-001 soak: 5 minutes of continuous fixture playback', (
    tester,
  ) async {
    await tester.pumpWidget(const app.RowbitSpikeApp());
    await tester.pumpAndSettle();

    final spike = RowbitSpike();
    await tester.tap(find.text('Play'));
    await tester.pump();
    await tester.runAsync(() async {
      await Future<void>.delayed(const Duration(milliseconds: 500));
    });

    final initial = spike.status();
    expect(initial.playing, isTrue, reason: initial.lastError);
    expect(initial.callbackErrors, 0);

    var previousCallbacks = initial.callbacks;
    var minDelta = 1 << 60;
    var maxDelta = 0;
    var stalledSamples = 0;
    var maxErrors = initial.callbackErrors;
    final stopwatch = Stopwatch()..start();
    final samples = <String>[];

    final sampleCount = _soakSeconds ~/ _sampleInterval.inSeconds;
    for (var i = 1; i <= sampleCount; i++) {
      await tester.runAsync(() async {
        await Future<void>.delayed(_sampleInterval);
      });
      final status = spike.status();
      final delta = status.callbacks - previousCallbacks;
      previousCallbacks = status.callbacks;
      if (delta <= 0) stalledSamples++;
      if (delta < minDelta) minDelta = delta;
      if (delta > maxDelta) maxDelta = delta;
      if (status.callbackErrors > maxErrors) maxErrors = status.callbackErrors;
      expect(status.playing, isTrue, reason: 'playback stopped unexpectedly');
      samples.add(
        't=${stopwatch.elapsed.inSeconds}s '
        'callbacks=${status.callbacks} delta=$delta '
        'frames=${status.callbackFramesLast} errors=${status.callbackErrors}',
      );
    }

    final finalStatus = spike.status();
    expect(finalStatus.playing, isTrue);
    expect(finalStatus.callbackErrors, 0);

    await tester.tap(find.text('Stop'));
    await tester.pump();
    await tester.runAsync(() async {
      await Future<void>.delayed(const Duration(milliseconds: 250));
    });
    expect(spike.status().playing, isFalse);

    // ignore: avoid_print
    print(
      'RB-001_SOAK_RESULT '
      'requestedSeconds=$_soakSeconds elapsedSeconds=${stopwatch.elapsed.inSeconds} '
      'backend=${finalStatus.backend} device=${finalStatus.device} '
      'rate=${finalStatus.sampleRate} channels=${finalStatus.channels} '
      'format=${finalStatus.sampleFormat} '
      'framesLast=${finalStatus.callbackFramesLast} '
      'framesMin=${finalStatus.callbackFramesMin} '
      'framesMax=${finalStatus.callbackFramesMax} '
      'callbacks=${finalStatus.callbacks} deltaMin=$minDelta deltaMax=$maxDelta '
      'callbacksPer10sMin=$minDelta callbacksPer10sMax=$maxDelta '
      'errors=${finalStatus.callbackErrors} maxErrors=$maxErrors '
      'stalledSamples=$stalledSamples',
    );
    // ignore: avoid_print
    print('RB-001_SOAK_SAMPLES ${samples.join(' | ')}');
  });
}
