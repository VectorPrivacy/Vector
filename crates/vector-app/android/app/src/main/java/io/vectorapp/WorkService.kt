package io.vectorapp

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat

/**
 * Runs for as long as Vector does something that shouldn't be cut short, such as moving a
 * community to new relays, so that it goes on in the background and after a swipe from recents.
 * Being swiped away asks the user back: some phones end the process soon after all the same.
 */
class WorkService : Service() {

    companion object {
        private const val CHANNEL_ID = "vector_work"
        private const val URGENT_CHANNEL_ID = "vector_work_urgent"
        private const val NOTIFICATION_ID = 3
        private const val URGENT_ID = 4

        /** Work is being held; set from start to stop. */
        @Volatile
        var active = false
            private set

        @JvmStatic
        fun start(context: Context) {
            active = true
            try {
                ContextCompat.startForegroundService(context, Intent(context, WorkService::class.java))
            } catch (e: Exception) {
                // Refused from the background (Android 12+): the work goes on, unheld.
                android.util.Log.w("WorkService", "start refused: ${e.message}")
            }
        }

        @JvmStatic
        fun stop(context: Context) {
            active = false
            context.stopService(Intent(context, WorkService::class.java))
            returned(context)
        }

        /** The user is back, or there is nothing left to come back for. */
        @JvmStatic
        fun returned(context: Context) {
            context.getSystemService(NotificationManager::class.java)?.cancel(URGENT_ID)
        }

        @JvmStatic
        fun channels(context: Context) {
            val manager = context.getSystemService(NotificationManager::class.java) ?: return
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL_ID, Strings.t("android-work-channel", "Moving communities"), NotificationManager.IMPORTANCE_LOW).apply {
                    description = Strings.t("android-work-channel-about", "Shown while a community moves to new relays")
                    setShowBadge(false)
                }
            )
            manager.createNotificationChannel(
                NotificationChannel(URGENT_CHANNEL_ID, Strings.t("android-work-urgent-channel", "Unfinished moves"), NotificationManager.IMPORTANCE_HIGH).apply {
                    description = Strings.t("android-work-urgent-channel-about", "Asks you back when Vector is closed before a move has finished")
                    enableVibration(true)
                }
            )
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        Strings.init(this)
        channels(this)
        val type = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC else 0
        val notification = build(CHANNEL_ID)
            .setContentTitle(Strings.t("android-work-moving", "Moving a community to new relays"))
            .setContentText(Strings.t("android-work-keep", "Keep Vector open until it's done"))
            .setOngoing(true)
            .setSilent(true)
            .setProgress(0, 0, true)
            .build()
        try {
            ServiceCompat.startForeground(this, NOTIFICATION_ID, notification, type)
        } catch (e: Exception) {
            android.util.Log.w("WorkService", "startForeground refused: ${e.message}")
            stopSelf()
        }
        return START_NOT_STICKY
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        val text = Strings.t("android-work-urgent-text", "A community is still moving to its new relays. Open Vector until it's done.")
        val urgent: Notification = build(URGENT_CHANNEL_ID)
            .setContentTitle(Strings.t("android-work-urgent", "Come back to Vector"))
            .setContentText(text)
            .setStyle(NotificationCompat.BigTextStyle().bigText(text))
            .setPriority(NotificationCompat.PRIORITY_MAX)
            .setCategory(NotificationCompat.CATEGORY_ERROR)
            .setAutoCancel(true)
            .build()
        getSystemService(NotificationManager::class.java)?.notify(URGENT_ID, urgent)
    }

    /** Android 15 gives a data sync six hours a day: past that the move resumes in the app. */
    override fun onTimeout(startId: Int, fgsType: Int) {
        stopSelf()
    }

    private fun build(channel: String): NotificationCompat.Builder {
        val open = PendingIntent.getActivity(
            this, 0,
            Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        return NotificationCompat.Builder(this, channel)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentIntent(open)
    }
}
