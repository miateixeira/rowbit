package com.example.rowbit_app

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Bundle
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

class MainActivity : FlutterActivity() {
    private var audioManager: AudioManager? = null
    private var focusRequest: AudioFocusRequest? = null

    // Implemented in Rust (rowbit_spike_ffi): stops the native audio stream.
    private external fun nativeStopAudio()

    override fun onCreate(savedInstanceState: Bundle?) {
        // Load through the JVM first so JNI_OnLoad can publish the Android
        // application context for cpal's AAudio backend before Dart uses FFI.
        System.loadLibrary("rowbit_spike")
        super.onCreate(savedInstanceState)
        audioManager = getSystemService(Context.AUDIO_SERVICE) as AudioManager
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(
            flutterEngine.dartExecutor.binaryMessenger,
            "rowbit_spike/lifecycle",
        ).setMethodCallHandler { call, result ->
            when (call.method) {
                "requestAudioFocus" -> result.success(requestAudioFocus())
                "abandonAudioFocus" -> {
                    abandonAudioFocus()
                    result.success(null)
                }
                else -> result.notImplemented()
            }
        }
    }

    private fun requestAudioFocus(): Boolean {
        abandonAudioFocus()
        val manager = audioManager ?: return false
        val attributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
            .build()
        val listener = AudioManager.OnAudioFocusChangeListener { change ->
            // Spike policy: stop cleanly on permanent/transient loss or duck.
            // The user can press Play again after the interruption; production
            // resume/duck behavior will be designed separately.
            if (change == AudioManager.AUDIOFOCUS_LOSS ||
                change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT ||
                change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK
            ) {
                nativeStopAudio()
            }
        }
        val request = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(attributes)
            .setOnAudioFocusChangeListener(listener)
            .setAcceptsDelayedFocusGain(false)
            .build()
        focusRequest = request
        return manager.requestAudioFocus(request) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
    }

    private fun abandonAudioFocus() {
        val manager = audioManager
        val request = focusRequest
        if (manager != null && request != null) {
            manager.abandonAudioFocusRequest(request)
        }
        focusRequest = null
    }

    override fun onStop() {
        abandonAudioFocus()
        super.onStop()
    }

    override fun onDestroy() {
        abandonAudioFocus()
        super.onDestroy()
    }
}
