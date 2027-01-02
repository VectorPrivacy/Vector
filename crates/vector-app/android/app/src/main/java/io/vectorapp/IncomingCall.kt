package io.vectorapp

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.os.Build
import android.os.SystemClock
import androidx.core.app.NotificationCompat
import androidx.core.app.Person
import androidx.core.graphics.drawable.IconCompat
import java.nio.ByteBuffer

/**
 * A call ringing while Vector isn't on screen: full screen over the lock screen where the
 * system allows it, a heads-up with Answer and Decline elsewhere, and a missed call once it
 * stops unanswered. Rust decides when; this only shows it.
 */
object IncomingCall {
    private const val RING_CHANNEL = "vector_incoming_calls"
    private const val MISSED_CHANNEL = "vector_missed_calls"
    private const val RING_ID = 3
    /** A little past the caller's own ring, so a lost withdrawal can't ring forever. */
    const val RING_MS = 65_000L

    const val EXTRA_CALL_ID = "call_id"
    const val EXTRA_CALL_NPUB = "call_npub"
    const val EXTRA_CALL_ANSWER = "call_answer"
    /** Proves an intent came from this app's ring: the activity is exported. */
    const val EXTRA_CALL_TOKEN = "call_token"

    /** A call's phase, as Rust numbers them. */
    const val RINGING = 0
    const val ACTIVE = 2
    private const val ENDED = 3
    const val ACTION_DECLINE = "io.vectorapp.ACTION_DECLINE_CALL"

    private data class Ringing(val callId: String, val npub: String, val name: String)

    @Volatile
    private var ringing: Ringing? = null

    /** What the lock screen may show of a call; held in memory only. */
    data class Call(
        val name: String = "", val avatar: String = "", val video: Boolean = false, val phase: Int = RINGING,
        val muted: Boolean = false, val since: Long = 0, val canVideo: Boolean = false, val camera: Boolean = false,
    )

    private val calls = java.util.concurrent.ConcurrentHashMap<String, Call>()

    /** The window showing a call hears of each change. */
    @Volatile
    var onChange: (() -> Unit)? = null

    fun call(callId: String) = calls[callId]

    fun finished(callId: String) = calls[callId]?.phase == ENDED

    /** A ring nothing ever took up or withdrew. */
    fun expire(callId: String) {
        if ((calls[callId]?.phase ?: RINGING) == RINGING) update(callId) { it.copy(phase = ENDED) }
    }

    private fun update(callId: String, change: (Call) -> Call) {
        calls[callId] = change(calls[callId] ?: Call())
        onChange?.invoke()
    }

    /** Every change to a call this process runs. */
    @JvmStatic
    fun state(callId: String, phase: Int, muted: Boolean, activeMs: Long, canVideo: Boolean, camera: Boolean) = update(callId) {
        it.copy(phase = phase, muted = muted, since = SystemClock.elapsedRealtime() - activeMs, canVideo = canVideo, camera = camera)
    }

    /** Their picture and ours, as [picture] numbers them. */
    const val PEER = 0
    const val MINE = 1

    /** The window showing a call takes its pictures. */
    @Volatile
    var onPicture: ((Int, Bitmap?) -> Unit)? = null

    /** Two a side, filled in turn, so the one on screen is never written to. */
    private val frames = arrayOf(arrayOfNulls<Bitmap>(2), arrayOfNulls<Bitmap>(2))
    private val next = intArrayOf(0, 0)

    /**
     * A call picture while the lock screen shows one: BGRA bytes, valid only during this call.
     * None clears it.
     */
    @JvmStatic
    fun picture(which: Int, pixels: ByteBuffer?, width: Int, height: Int) {
        val show = onPicture ?: return
        if (pixels == null) return show(which, null)
        val i = next[which]
        next[which] = 1 - i
        val held = frames[which][i]?.takeIf { it.width == width && it.height == height }
        val bitmap = held ?: Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888).also { frames[which][i] = it }
        bitmap.copyPixelsFromBuffer(pixels)
        show(which, bitmap)
    }

    /**
     * The token of this call's ring, made once. On disk, so a tap still counts after the process
     * that rang has gone.
     */
    private fun token(context: Context, callId: String): String {
        val prefs = context.getSharedPreferences("vector_ring", Context.MODE_PRIVATE)
        val held = prefs.getString("token", null)?.takeIf { prefs.getString("call", null) == callId }
        val token = held ?: java.util.UUID.randomUUID().toString()
        prefs.edit().putString("call", callId).putString("token", token)
            .putLong("until", System.currentTimeMillis() + RING_MS + 5_000).apply()
        return token
    }

    fun genuine(context: Context, callId: String, token: String?): Boolean {
        val prefs = context.getSharedPreferences("vector_ring", Context.MODE_PRIVATE)
        return token != null && token == prefs.getString("token", null) &&
            callId == prefs.getString("call", null) && System.currentTimeMillis() < prefs.getLong("until", 0)
    }

    init {
        System.loadLibrary("vector_app")
    }

    @JvmStatic
    external fun nativeDecline(callId: String, npub: String)

    @JvmStatic
    fun ring(context: Context, callId: String, npub: String, name: String, avatarPath: String, video: Boolean) {
        Strings.init(context)
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        channels(context)
        ringing = Ringing(callId, npub, name)
        calls.values.removeAll { it.phase == ENDED }
        update(callId) { it.copy(name = name, avatar = avatarPath, video = video) }
        val show = activity(context, callId, npub, false, 20)
        val answer = activity(context, callId, npub, true, 21)
        val decline = PendingIntent.getBroadcast(
            context, 22,
            Intent(context, NotificationActionReceiver::class.java)
                .setAction(ACTION_DECLINE)
                .putExtra("chat_id", npub)
                .putExtra(EXTRA_CALL_ID, callId),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val person = Person.Builder().setName(name).setImportant(true).apply {
            avatar(avatarPath)?.let { setIcon(it) }
        }.build()
        val builder = NotificationCompat.Builder(context, RING_CHANNEL)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(name)
            .setContentText(if (video) Strings.t("android-call-incoming-video", "Incoming video call") else Strings.t("android-call-incoming", "Incoming call"))
            .setCategory(NotificationCompat.CATEGORY_CALL)
            .setPriority(NotificationCompat.PRIORITY_MAX)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setOngoing(true)
            .setAutoCancel(false)
            .setTimeoutAfter(RING_MS)
            .setContentIntent(show)
            .setFullScreenIntent(show, true)
        // The call style needs a full-screen intent the system will honour; without one, the
        // same two buttons as plain actions.
        val fullScreen = Build.VERSION.SDK_INT < 34 || manager.canUseFullScreenIntent()
        if (fullScreen) {
            builder.setStyle(NotificationCompat.CallStyle.forIncomingCall(person, decline, answer))
        } else {
            builder.addAction(0, Strings.t("android-call-decline", "Decline"), decline)
                .addAction(0, Strings.t("android-call-answer", "Answer"), answer)
        }
        val notification = builder.build()
        // Rings until answered, declined or withdrawn, as a phone does.
        notification.flags = notification.flags or Notification.FLAG_INSISTENT
        try {
            manager.notify(RING_ID, notification)
        } catch (e: Exception) {
            android.util.Log.w("IncomingCall", "ring refused: ${e.message}")
        }
    }

    /** The ring stopped: taken up, or missed (timed out, or withdrawn by the caller). */
    @JvmStatic
    fun over(context: Context, callId: String, missed: Boolean) {
        val r = ringing ?: return
        if (r.callId != callId) return
        ringing = null
        Strings.init(context)
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        manager.cancel(RING_ID)
        if (!missed) return
        update(callId) { it.copy(phase = ENDED) }
        channels(context)
        val open = PendingIntent.getActivity(
            context, ("missed:" + r.npub).hashCode(),
            Intent(context, MainActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
                .putExtra("chat_id", r.npub),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val missedCall = NotificationCompat.Builder(context, MISSED_CHANNEL)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(r.name)
            .setContentText(Strings.t("android-call-missed", "Missed call"))
            .setCategory(NotificationCompat.CATEGORY_MISSED_CALL)
            .setAutoCancel(true)
            .setContentIntent(open)
            .build()
        try {
            manager.notify(("missed:" + r.npub).hashCode(), missedCall)
        } catch (e: Exception) {
            android.util.Log.w("IncomingCall", "missed call refused: ${e.message}")
        }
    }

    /** A call that rang here only as a push, missed by its caller's word. */
    @JvmStatic
    fun missed(context: Context, callId: String, npub: String, name: String) {
        if (ringing?.callId != callId) ringing = Ringing(callId, npub, name)
        over(context, callId, true)
    }

    /** Declined from the notification. */
    @JvmStatic
    fun decline(context: Context, callId: String, npub: String) {
        if (ringing?.callId == callId) ringing = null
        context.getSystemService(NotificationManager::class.java)?.cancel(RING_ID)
        update(callId) { it.copy(phase = ENDED) }
        nativeDecline(callId, npub)
    }

    private fun activity(context: Context, callId: String, npub: String, answer: Boolean, request: Int): PendingIntent =
        PendingIntent.getActivity(
            context, request,
            Intent(context, MainActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
                .putExtra(EXTRA_CALL_ID, callId)
                .putExtra(EXTRA_CALL_NPUB, npub)
                .putExtra(EXTRA_CALL_ANSWER, answer)
                .putExtra(EXTRA_CALL_TOKEN, token(context, callId)),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

    fun avatar(path: String): IconCompat? {
        if (path.isEmpty()) return null
        return try {
            BitmapFactory.decodeFile(path)?.let { IconCompat.createWithBitmap(it) }
        } catch (_: Exception) {
            null
        }
    }

    @JvmStatic
    fun channels(context: Context) {
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        run {
            val ring = NotificationChannel(RING_CHANNEL, Strings.t("android-channel-ring", "Incoming calls"), NotificationManager.IMPORTANCE_HIGH).apply {
                description = Strings.t("android-channel-ring-about", "Rings when someone calls you")
                setSound(
                    RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE),
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE)
                        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                        .build()
                )
                enableVibration(true)
                vibrationPattern = longArrayOf(0, 800, 600, 800, 600)
                lockscreenVisibility = Notification.VISIBILITY_PUBLIC
            }
            manager.createNotificationChannel(ring)
        }
        run {
            val missed = NotificationChannel(MISSED_CHANNEL, Strings.t("android-channel-missed", "Missed calls"), NotificationManager.IMPORTANCE_DEFAULT).apply {
                description = Strings.t("android-channel-missed-about", "Calls you didn't answer")
            }
            manager.createNotificationChannel(missed)
        }
    }
}
