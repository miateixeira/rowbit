package com.example.rowbit_app

import android.app.Service
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.IBinder
import android.util.Log

/**
 * Debug-only RB-001 probe: asks Android for audio focus without playing audio,
 * so a foreground Rowbit Spike session receives a real focus-loss callback.
 * Start with:
 *   adb shell am startservice -n com.example.rowbit_app/.FocusProbeService
 */
class FocusProbeService : Service() {
    private var focusRequest: AudioFocusRequest? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val manager = getSystemService(Context.AUDIO_SERVICE) as AudioManager
        val attributes = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_MEDIA)
            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
            .build()
        val request = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(attributes)
            .build()
        val result = manager.requestAudioFocus(request)
        Log.i("RowbitFocusProbe", "requestAudioFocus result=$result")
        focusRequest = request
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        focusRequest?.let { request ->
            val manager = getSystemService(Context.AUDIO_SERVICE) as AudioManager
            manager.abandonAudioFocusRequest(request)
        }
        focusRequest = null
        super.onDestroy()
    }
}
