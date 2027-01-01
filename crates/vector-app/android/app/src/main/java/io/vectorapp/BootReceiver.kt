package io.vectorapp

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** Back in the background after a restart or an update, when the user keeps Vector listening. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED && intent.action != Intent.ACTION_MY_PACKAGE_REPLACED) return
        if (VectorBatteryHelper.getBackgroundServiceEnabled(context)) {
            // Refused when the boot exemption doesn't apply (a replayed broadcast, a restricted
            // app): push still covers it, and a throw here would crash the process.
            try {
                context.startForegroundService(Intent(context, VectorNotificationService::class.java))
            } catch (e: IllegalStateException) {
                android.util.Log.w("BootReceiver", "background service refused: ${e.message}")
            }
        }
    }
}
