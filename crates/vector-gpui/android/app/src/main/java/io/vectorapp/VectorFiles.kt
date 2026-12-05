package io.vectorapp

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.core.content.FileProvider
import java.io.File

/**
 * Native file helpers bridged from Rust via JNI static calls.
 *
 * Intent / FileProvider / MediaScanner work lives here in type-checked Kotlin
 * rather than raw JNI. Each method takes the Context as its first argument so
 * the helper holds no static state.
 */
object VectorFiles {
    /**
     * Vector's public download directory under app-specific external *media*
     * storage: /storage/emulated/0/Android/media/<pkg>/Vector.
     *
     * Chosen over /Android/data/<pkg>/ because the media path stays browsable
     * in file managers (Google hid /Android/data on Android 11+) and is
     * eligible for gallery indexing — all with no runtime permission. Returns
     * the absolute path, or null if external media storage is unavailable.
     */
    @JvmStatic
    @Suppress("DEPRECATION") // No replacement keeps this path, browsable and permission-free.
    fun externalMediaDir(context: Context): String? {
        val base = context.externalMediaDirs.firstOrNull { it != null } ?: return null
        val dir = File(base, "Vector")
        if (!dir.exists()) dir.mkdirs()
        return dir.absolutePath
    }

    /**
     * Where the user's own copies go: the public Download/Vector, which outlives the app and
     * shows in the gallery as "Vector". Android 11+ only; earlier, null (the media dir serves).
     * A folder made here starts hidden when the media dir was hidden.
     */
    @JvmStatic
    fun publicDir(context: Context): String? {
        if (android.os.Build.VERSION.SDK_INT < android.os.Build.VERSION_CODES.R) return null
        return try {
            val base = android.os.Environment.getExternalStoragePublicDirectory(android.os.Environment.DIRECTORY_DOWNLOADS)
            val dir = File(base, "Vector")
            if (!dir.exists()) {
                if (!dir.mkdirs()) return null
                val legacy = externalMediaDir(context)?.let { File(it, ".nomedia") }
                if (legacy != null && legacy.exists()) File(dir, ".nomedia").createNewFile()
            }
            if (dir.isDirectory && dir.canWrite()) dir.absolutePath else null
        } catch (_: Throwable) {
            null
        }
    }

    /** Documents being written, held open until the writer is done: closing one is what
     *  tells its provider what was written, so a file manager shows its real size. */
    private val writing = java.util.concurrent.ConcurrentHashMap<String, ParcelFileDescriptor>()

    /**
     * A writable file descriptor for a document the user picked (ACTION_CREATE_DOCUMENT),
     * truncated, owned by the caller from here; [finishWrite] once it's closed. -1 if it can't be opened.
     */
    @JvmStatic
    fun openForWrite(context: Context, uri: String): Int {
        return try {
            val pfd = context.contentResolver.openFileDescriptor(Uri.parse(uri), "wt") ?: return -1
            writing.put(uri, pfd)?.close()
            pfd.dup().detachFd()
        } catch (_: Throwable) {
            -1
        }
    }

    /** The caller has closed its descriptor for `uri`: let the provider record the file. */
    @JvmStatic
    fun finishWrite(uri: String) {
        try {
            writing.remove(uri)?.close()
        } catch (_: Throwable) {
        }
    }

    /** Remove a picked document a failed write left behind. */
    @JvmStatic
    fun deleteDocument(context: Context, uri: String) {
        try {
            android.provider.DocumentsContract.deleteDocument(context.contentResolver, Uri.parse(uri))
        } catch (_: Throwable) {
        }
    }

    /**
     * Ask the system MediaScanner to index a file so it shows up in the gallery
     * and file managers promptly instead of after the next full scan.
     */
    @JvmStatic
    fun scanFile(context: Context, path: String) {
        try {
            MediaScannerConnection.scanFile(context, arrayOf(path), null, null)
        } catch (_: Throwable) {
            // Best-effort: the file is still on disk and browsable regardless.
        }
    }

    /**
     * Batch variant of [scanFile] — indexes many files in a single scanner
     * request. Used by the migration to avoid per-file JNI + connection churn
     * for users with thousands of files.
     */
    @JvmStatic
    fun scanFiles(context: Context, paths: Array<String>) {
        try {
            if (paths.isNotEmpty()) {
                MediaScannerConnection.scanFile(context, paths, null, null)
            }
        } catch (_: Throwable) {
        }
    }

    /**
     * Open a file with the user's chosen app via an ACTION_VIEW chooser.
     * Hands out a content:// URI through the app's FileProvider with a
     * temporary read grant. Returns true if an activity was launched.
     */
    @JvmStatic
    fun openFile(context: Context, path: String): Boolean {
        return try {
            val file = File(path)
            if (!file.exists()) return false
            val authority = context.packageName + ".fileprovider"
            val uri: Uri = FileProvider.getUriForFile(context, authority, file)

            // An .apk goes to the package installer, which matches ONLY the exact
            // package-archive type. Android's own MimeTypeMap has no entry for
            // "apk", so the FileProvider answered application/octet-stream, no
            // activity matched, and the tap looked like it did nothing at all.
            if (file.extension.equals("apk", ignoreCase = true)) {
                return installApk(context, uri)
            }

            val mime = context.contentResolver.getType(uri) ?: "*/*"
            val view = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, mime)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            val chooser = Intent.createChooser(view, Strings.t("android-open-with", "Open with")).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            context.startActivity(chooser)
            true
        } catch (_: Throwable) {
            false
        }
    }

    /**
     * Hand an .apk to the system package installer.
     *
     * No chooser: the installer is the only legitimate handler, and a chooser
     * would invite a lookalike to sit beside it. The system owns the entire
     * install UI from here — Vector only points at the file, the user decides.
     *
     * Since Android 8 the user must ALSO trust Vector as an install source.
     * Until they do, the install intent silently does nothing, so send them to
     * that toggle rather than leave another dead tap.
     */
    private fun installApk(context: Context, uri: Uri): Boolean {
        if (!context.packageManager.canRequestPackageInstalls()) {
            val settings = Intent(
                android.provider.Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:" + context.packageName)
            ).apply { addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) }
            context.startActivity(settings)
            return true
        }
        val install = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(install)
        return true
    }

    /**
     * Whether the user has trusted Vector as an install source. Always true below
     * Android 8, where the setting is device-wide rather than per-app. Lets the UI
     * say what will happen before the tap.
     */
    @JvmStatic
    fun canInstallApks(context: Context): Boolean {
        return context.packageManager.canRequestPackageInstalls()
    }

    /**
     * Share a file through Android's share sheet (ACTION_SEND), handing out a
     * content:// URI via the FileProvider with a temporary read grant. Returns
     * true if the share sheet was launched.
     */
    @JvmStatic
    fun shareFile(context: Context, path: String): Boolean {
        return try {
            val file = File(path)
            if (!file.exists()) return false
            val authority = context.packageName + ".fileprovider"
            val uri: Uri = FileProvider.getUriForFile(context, authority, file)
            val mime = context.contentResolver.getType(uri) ?: "*/*"
            val send = Intent(Intent.ACTION_SEND).apply {
                type = mime
                putExtra(Intent.EXTRA_STREAM, uri)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            val chooser = Intent.createChooser(send, Strings.t("android-share", "Share")).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            context.startActivity(chooser)
            true
        } catch (_: Throwable) {
            false
        }
    }

    /** Share plain text through Android's share sheet (ACTION_SEND, EXTRA_TEXT): no file. */
    @JvmStatic
    fun shareText(context: Context, text: String): Boolean {
        return try {
            val send = Intent(Intent.ACTION_SEND).apply {
                type = "text/plain"
                putExtra(Intent.EXTRA_TEXT, text)
            }
            val chooser = Intent.createChooser(send, Strings.t("android-share", "Share")).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            context.startActivity(chooser)
            true
        } catch (_: Throwable) {
            false
        }
    }

    /**
     * Put files on the system clipboard as content:// URIs (via the FileProvider)
     * so they paste into apps that accept files. Mirrors [shareFile] but targets
     * the clipboard instead of a share sheet. Returns true if a clip was set.
     */
    @JvmStatic
    fun copyFilesToClipboard(context: Context, paths: Array<String>): Boolean {
        return try {
            val authority = context.packageName + ".fileprovider"
            val resolver = context.contentResolver
            var clip: ClipData? = null
            for (p in paths) {
                val file = File(p)
                if (!file.exists()) continue
                val uri: Uri = FileProvider.getUriForFile(context, authority, file)
                if (clip == null) {
                    clip = ClipData.newUri(resolver, file.name, uri)
                } else {
                    clip.addItem(ClipData.Item(uri))
                }
            }
            val built = clip ?: return false
            val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
            clipboard.setPrimaryClip(built)
            true
        } catch (_: Throwable) {
            false
        }
    }

    /**
     * Return the content:// URIs of files on the clipboard. They're handed back
     * verbatim (not copied to disk) so they flow through the same content-URI
     * pipeline as a shared file — openFilePreview/cache_android_file read + cache
     * the bytes immediately while the read grant is live. Text-only clips (no URI
     * items) yield an empty array; clipboard reads require the app foregrounded
     * (Android 10+), and a denial just yields an empty array.
     */
    @JvmStatic
    fun readClipboardFiles(context: Context): Array<String> {
        return try {
            val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
            val clip = clipboard.primaryClip ?: return emptyArray()
            val out = ArrayList<String>()
            for (i in 0 until clip.itemCount) {
                val uri = clip.getItemAt(i).uri ?: continue
                if (uri.scheme == "content") out.add(uri.toString())
            }
            out.toTypedArray()
        } catch (_: Throwable) {
            emptyArray()
        }
    }
}
