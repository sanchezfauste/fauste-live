package com.sanchezfauste.faustelive

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.media.AudioAttributes
import android.media.AudioDeviceCallback
import android.media.AudioDeviceInfo
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.os.Binder
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.os.Process
import android.os.SystemClock
import android.util.Log

/**
 * Holds the engine, in a process of its own (spec §3.4). The window is bound
 * to it while it is there. While the show is on, or something sounds, it is
 * also in the foreground, so it stays without the window, and the processor
 * stays awake (N2).
 *
 * The media buttons do nothing (N4). If the system ends it, nothing sounds
 * when it comes back (N3).
 */
class EngineService : Service() {
    private val handler = Handler(Looper.getMainLooper())
    private var session: MediaSession? = null
    private var focus: AudioFocusRequest? = null
    private var awake: PowerManager.WakeLock? = null

    /** When it was last needed. */
    private var needed = 0L
    private var held = false
    private var shown: Pair<String, String>? = null

    /** Something else than the speaker of the device was there. */
    private var hadAnother = false

    private val devices = object : AudioDeviceCallback() {
        override fun onAudioDevicesAdded(added: Array<out AudioDeviceInfo>) = followOutputs()
        override fun onAudioDevicesRemoved(removed: Array<out AudioDeviceInfo>) = followOutputs()
    }

    /** It comes before the sound changes of place, and the list after. */
    private val unplugged = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (hadAnother) Engine.setGone(true)
            handler.postDelayed({ followOutputs() }, SETTLE_MS)
        }
    }

    private val follow = object : Runnable {
        override fun run() {
            follow()
            handler.postDelayed(this, POLL_MS)
        }
    }

    override fun onCreate() {
        super.onCreate()
        notifications().createNotificationChannel(
            NotificationChannel(CHANNEL, getString(R.string.channel), NotificationManager.IMPORTANCE_LOW)
        )
        awake = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "faustelive:show")
            .apply { setReferenceCounted(false) }
        session = MediaSession(this, "FausteLive").apply {
            setPlaybackState(PlaybackState.Builder().setActions(0).build())
            setCallback(object : MediaSession.Callback() {
                override fun onMediaButtonEvent(mediaButtonIntent: Intent): Boolean = true
            })
        }
        Engine.start(applicationContext, filesDir.path)
        getSystemService(AudioManager::class.java).registerAudioDeviceCallback(devices, handler)
        registerReceiver(unplugged, IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY))
        handler.post(follow)
    }

    override fun onBind(intent: Intent?): IBinder {
        Engine.start(applicationContext, filesDir.path)
        return Binder()
    }

    override fun onUnbind(intent: Intent?): Boolean = true

    override fun onRebind(intent: Intent?) {
        Engine.start(applicationContext, filesDir.path)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        startForeground(NOTIFICATION, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
        return START_NOT_STICKY
    }

    /** No window, and no show that needs it. */
    override fun onDestroy() {
        handler.removeCallbacks(follow)
        getSystemService(AudioManager::class.java).unregisterAudioDeviceCallback(devices)
        unregisterReceiver(unplugged)
        letGo()
        session?.release()
        Engine.close(filesDir.path)
        super.onDestroy()
        Process.killProcess(Process.myPid())
    }

    private fun follow() {
        val state = Engine.state()
        val now = SystemClock.elapsedRealtime()
        if (state and Engine.ACTIVE != 0) {
            needed = now
            if (!held) hold()
        } else if (held && (now - needed > CALM_MS || state and Engine.RUNS == 0)) {
            letGo()
        }
        if (held) {
            followFocus()
            val text = Engine.show() to Engine.sounding()
            if (text != shown) {
                shown = text
                notifications().notify(NOTIFICATION, notification())
            }
        }
    }

    private fun followOutputs() {
        val outputs = getSystemService(AudioManager::class.java)
            .getDevices(AudioManager.GET_DEVICES_OUTPUTS)
        val another = outputs.any { it.type !in OWN }
        if (another) {
            Engine.setGone(false)
        } else if (hadAnother) {
            Engine.setGone(true)
        }
        hadAnother = another
    }

    private fun hold() {
        held = true
        // Without a limit: a show lasts as long as it lasts, and it is let go
        // when nothing needs it.
        @Suppress("WakelockTimeout")
        awake?.acquire()
        session?.isActive = true
        try {
            startForegroundService(Intent(this, EngineService::class.java))
        } catch (e: IllegalStateException) {
            // The system refuses it to an application that is not seen. It is
            // tried again.
            Log.w(TAG, "the service is not in the foreground", e)
            held = false
        }
    }

    private fun letGo() {
        if (!held) return
        held = false
        shown = null
        awake?.release()
        session?.isActive = false
        abandonFocus()
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    /** Only while something sounds: the music of others may play before. */
    private fun followFocus() {
        if (Engine.sounding().isEmpty()) {
            abandonFocus()
        } else if (focus == null) {
            requestFocus()
        }
    }

    private fun abandonFocus() {
        focus?.let { getSystemService(AudioManager::class.java).abandonAudioFocusRequest(it) }
        focus = null
    }

    /** One that is lost is told, and changes nothing of the show (N4). */
    private fun requestFocus() {
        val request = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build()
            )
            // The system must not turn the show down by itself.
            .setWillPauseWhenDucked(true)
            .setOnAudioFocusChangeListener { change -> if (change < 0) Engine.soundTaken() }
            .build()
        focus = request
        val granted = getSystemService(AudioManager::class.java).requestAudioFocus(request)
        if (granted != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) Engine.soundTaken()
    }

    private fun notification(): Notification {
        val open = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val text = Engine.sounding().ifEmpty { getString(R.string.nothing_sounds) }
        return Notification.Builder(this, CHANNEL)
            .setContentTitle(Engine.show().ifEmpty { getString(R.string.app_name) })
            .setContentText(text.lineSequence().first())
            .setStyle(Notification.BigTextStyle().bigText(text))
            .setSmallIcon(R.drawable.ic_notification)
            .setContentIntent(open)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .build()
    }

    private fun notifications() = getSystemService(NotificationManager::class.java)

    private companion object {
        const val TAG = "fauste"
        const val CHANNEL = "show"
        const val NOTIFICATION = 1
        const val POLL_MS = 250L
        const val SETTLE_MS = 1_000L

        /** What is always there. */
        val OWN = setOf(
            AudioDeviceInfo.TYPE_BUILTIN_EARPIECE,
            AudioDeviceInfo.TYPE_BUILTIN_SPEAKER,
            AudioDeviceInfo.TYPE_BUILTIN_SPEAKER_SAFE,
            AudioDeviceInfo.TYPE_REMOTE_SUBMIX,
            AudioDeviceInfo.TYPE_TELEPHONY,
        )

        /** The silence between two cues of a rehearsal changes nothing. */
        const val CALM_MS = 60_000L
    }
}
