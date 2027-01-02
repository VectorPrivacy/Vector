package io.vectorapp

import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.media.AudioManager
import android.net.Uri
import android.os.Build
import android.os.PersistableBundle
import android.util.Log
import java.io.File

/**
 * Automatic updates, sideloaded builds only. Android 12+ lets an app update itself without asking
 * once it may install apps; installing ends the process, so it happens while the phone is idle.
 */
object VectorSelfUpdate {
    private const val TAG = "VectorSelfUpdate"
    private const val JOB_ID = 4101
    private const val PREFS = "vector_update"
    private const val NEEDS_TAP = "needs_tap"
    private const val PATH = "path"
    private const val BUILD = "build"

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun markNeedsTap(context: Context) {
        prefs(context).edit().putBoolean(NEEDS_TAP, true).apply()
    }

    /** True when the system wouldn't install the waiting update without the user. */
    @JvmStatic
    fun needsTap(context: Context): Boolean = prefs(context).getBoolean(NEEDS_TAP, false)

    /** Open "Install unknown apps" for Vector, where a quiet update could use it. */
    @JvmStatic
    fun askPermission(context: Context) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
        if (context.packageManager.canRequestPackageInstalls()) return
        context.startActivity(
            Intent(
                android.provider.Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:" + context.packageName)
            ).apply { addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) }
        )
    }

    /** Install the APK at `path` when the phone is next idle; false when only a tap can. */
    @JvmStatic
    fun schedule(context: Context, path: String): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return false
        if (!context.packageManager.canRequestPackageInstalls()) return false
        val jobs = context.getSystemService(JobScheduler::class.java) ?: return false
        // Every release has the same file name, so the write time tells one download from the next.
        val build = "$path:${File(path).lastModified()}"
        if (prefs(context).getString(BUILD, null) != build) {
            prefs(context).edit().putString(BUILD, build).remove(NEEDS_TAP).apply()
        }
        // Refused once: only a tap installs this one.
        if (needsTap(context)) return false
        // Rescheduling the same job restarts its idle wait.
        if (jobs.getPendingJob(JOB_ID)?.extras?.getString(PATH) == path) return true
        val extras = PersistableBundle().apply { putString(PATH, path) }
        val job = JobInfo.Builder(JOB_ID, ComponentName(context, UpdateJobService::class.java))
            .setRequiresDeviceIdle(true)
            .setPersisted(true)
            .setExtras(extras)
            .build()
        return jobs.schedule(job) == JobScheduler.RESULT_SUCCESS
    }

    @JvmStatic
    fun cancel(context: Context) {
        context.getSystemService(JobScheduler::class.java)?.cancel(JOB_ID)
        prefs(context).edit().remove(NEEDS_TAP).apply()
    }

    /** Whether ending the process now would cut something off. */
    fun busy(context: Context): Boolean =
        MainActivity.visible || CallService.active || WorkService.active ||
            context.getSystemService(AudioManager::class.java)?.isMusicActive == true

    fun path(params: JobParameters): String? = params.extras.getString(PATH)

    /** Hand the APK to the package installer, asking for no one. */
    fun commit(context: Context, file: File) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
        val installed = VectorUpdates.installedSignatureSha256(context)
        if (installed == null || installed != VectorUpdates.apkSignatureSha256(context, file.path)) {
            Log.w(TAG, "waiting APK is not signed like this copy")
            file.delete()
            return
        }
        val installer = context.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setAppPackageName(context.packageName)
        params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
        val id = installer.createSession(params)
        try {
            installer.openSession(id).use { session ->
                session.openWrite("vector.apk", 0, file.length()).use { out ->
                    file.inputStream().use { it.copyTo(out) }
                    session.fsync(out)
                }
                val status = PendingIntent.getBroadcast(
                    context,
                    id,
                    Intent(context, UpdateStatusReceiver::class.java),
                    // The system fills the result in.
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE
                )
                session.commit(status.intentSender)
            }
        } catch (e: Exception) {
            Log.w(TAG, "quiet install failed: ${e.message}")
            installer.abandonSession(id)
            markNeedsTap(context)
        }
    }
}

class UpdateJobService : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        val file = VectorSelfUpdate.path(params)?.let(::File)
        if (file == null || !file.isFile) return false
        if (VectorSelfUpdate.busy(this)) {
            jobFinished(params, true)
            return true
        }
        Thread {
            VectorSelfUpdate.commit(applicationContext, file)
            jobFinished(params, false)
        }.start()
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean = true
}

class UpdateStatusReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)
        if (status == PackageInstaller.STATUS_SUCCESS) return
        // Nothing may open a prompt from here: Vector asks next time it is on screen.
        Log.w("VectorSelfUpdate", "install status $status: ${intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)}")
        VectorSelfUpdate.markNeedsTap(context)
        val id = intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -1)
        if (status == PackageInstaller.STATUS_PENDING_USER_ACTION && id >= 0) {
            runCatching { context.packageManager.packageInstaller.abandonSession(id) }
        }
    }
}
