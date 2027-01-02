package io.vectorapp

import android.Manifest
import android.content.Intent
import android.os.PowerManager
import android.content.IntentFilter
import android.content.Context
import android.content.BroadcastReceiver
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.net.Uri
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.result.contract.ActivityResultContracts
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.WindowManager
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import io.vectorapp.ui.Bridge
import io.vectorapp.ui.VectorView
import io.vectorapp.ui.Picked

/** The whole app: GPUI draws every pixel of [view] and hears the activity's life through [Bridge]. */
class MainActivity : ComponentActivity() {
    lateinit var view: VectorView
        private set

    private val NOTIFICATION_PERMISSION_REQUEST = 1001

    private val callCover = CallCover(this)
    private var resumed = false

    private val picker = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val id = pickId
        pickId = 0
        val data = result.data.takeIf { result.resultCode == RESULT_OK }
        val uris = buildList {
            data?.clipData?.let { clip -> for (i in 0 until clip.itemCount) add(clip.getItemAt(i).uri) }
            if (isEmpty()) data?.data?.let(::add)
        }
        if (uris.isEmpty()) {
            Bridge.nativePicked(id, null)
        } else {
            Thread { Bridge.nativePicked(id, Picked.copy(applicationContext, uris)) }.start()
        }
    }

    fun pickFiles(id: Int, multiple: Boolean, extensions: Array<String>) {
        // One picker at a time: one still open answers as cancelled.
        if (pickId != 0) Bridge.nativePicked(pickId, null)
        pickId = id
        val types = Picked.mimeTypes(extensions)
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = types.singleOrNull() ?: "*/*"
            if (types.size > 1) putExtra(Intent.EXTRA_MIME_TYPES, types.toTypedArray())
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, multiple)
        }
        try {
            picker.launch(intent)
        } catch (_: android.content.ActivityNotFoundException) {
            pickId = 0
            Bridge.nativePicked(id, null)
        }
    }

    private val folderPicker = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val id = pickId
        pickId = 0
        val tree = result.data?.data?.takeIf { result.resultCode == RESULT_OK }
        if (tree == null) {
            Bridge.nativePicked(id, null)
        } else {
            Thread { Bridge.nativePicked(id, Picked.copyTree(applicationContext, tree)) }.start()
        }
    }

    fun pickFolder(id: Int) {
        if (pickId != 0) Bridge.nativePicked(pickId, null)
        pickId = id
        try {
            folderPicker.launch(Intent(Intent.ACTION_OPEN_DOCUMENT_TREE))
        } catch (_: android.content.ActivityNotFoundException) {
            pickId = 0
            Bridge.nativePicked(id, arrayOf())
        }
    }

    /** The save picker GPUI has open; 0 is none. */
    private var saveId = 0
    private val saver = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val id = saveId
        saveId = 0
        Bridge.nativeSaveTo(id, result.data?.data?.takeIf { result.resultCode == RESULT_OK }?.toString())
    }

    fun saveFile(id: Int, name: String) {
        if (saveId != 0) Bridge.nativeSaveTo(saveId, null)
        saveId = id
        val ext = name.substringAfterLast('.', "").lowercase()
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = android.webkit.MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "application/octet-stream"
            putExtra(Intent.EXTRA_TITLE, name)
        }
        try {
            saver.launch(intent)
        } catch (_: android.content.ActivityNotFoundException) {
            saveId = 0
            Bridge.nativeSaveTo(id, null)
        }
    }

    companion object {
        /** On screen, where ending the process would be seen. */
        @Volatile
        var visible = false
            private set

        /**
         * The picker GPUI has open, by the id its answer goes back with; 0 is none. Static, so a
         * recreated activity still answers it.
         */
        private var pickId = 0

        /** Test builds run the benchmark on it; other builds ignore it. */
        private const val EXTRA_BENCH = "io.vectorapp.BENCH"
        /** Test builds open the Mini App file at this path, alone; other builds ignore it. */
        private const val EXTRA_XDC = "io.vectorapp.XDC"
        /** Test builds take these steps once the main screen is up; other builds ignore them. */
        private const val EXTRA_DEV = "io.vectorapp.DEV"
        /** The ring's notification was tapped (`answer` false) or answered. */
        @JvmStatic
        external fun nativeOnCallTap(callId: String, npub: String, answer: Boolean)
        /** A message notification was tapped. */
        @JvmStatic
        external fun nativeOnNotificationTap(chatId: String)
        /** Another app shared into Vector: the files' copies by path, and any text. */
        @JvmStatic
        external fun nativeOnShare(files: Array<String>, text: String)
        /** Test builds: run Settings' performance benchmark (`--ez io.vectorapp.BENCH true`). */
        @JvmStatic
        external fun nativeOnBench()
        @JvmStatic
        external fun nativeOnXdc(path: String)
        @JvmStatic
        external fun nativeOnDev(steps: String)
    }

    /** The desktop client's glue (calls, permissions) holds this activity while it lives. */
    private external fun nativeCreated()
    private external fun nativeDestroyed()
    private external fun nativeForeground(on: Boolean)
    private external fun nativeCallPictures(on: Boolean)
    private external fun nativeCallCamera(on: Boolean)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Strings.init(this)
        NetworkWatch.start(this)
        WindowCompat.setDecorFitsSystemWindows(window, false)
        // One size whether the bars show or not: a window that grows around the camera's cutout
        // rebuilds its surface, black until it draws again. What draws in it keeps clear instead.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes = window.attributes.apply {
                layoutInDisplayCutoutMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
                } else {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
                }
            }
        }
        // Below Android 11 the keyboard's height is only in the insets of a resizing window.
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            @Suppress("DEPRECATION")
            window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
        }
        view = VectorView(this)
        setContentView(view)
        Bridge.attach(this)
        // The newest callback wins Back: a Mini App covers the chat, so it registers after.
        onBackPressedDispatcher.addCallback(this, Bridge.back)
        io.vectorapp.ui.MiniAppHost.attach(this)
        nativeCreated()
        callCover.create()
        configuration(resources.configuration)
        ViewCompat.setOnApplyWindowInsetsListener(view) { _, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            val ime = insets.getInsets(WindowInsetsCompat.Type.ime()).bottom
            io.vectorapp.ui.MiniAppHost.clear(insets.getInsets(WindowInsetsCompat.Type.displayCutout()))
            Bridge.nativeInsets(bars.top.toFloat(), bars.right.toFloat(), bars.bottom.toFloat(), bars.left.toFloat(), ime.toFloat())
            WindowInsetsCompat.CONSUMED
        }
        VectorNotificationService.createChannels(this)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), NOTIFICATION_PERMISSION_REQUEST)
        }
        if (VectorBatteryHelper.getBackgroundServiceEnabled(this)) VectorBatteryHelper.startBackgroundService(this)
        link(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        link(intent)
    }

    private fun link(intent: Intent?) {
        intent ?: return
        val callNpub = intent.getStringExtra(IncomingCall.EXTRA_CALL_NPUB)
        if (!callNpub.isNullOrEmpty()) {
            val callId = intent.getStringExtra(IncomingCall.EXTRA_CALL_ID) ?: ""
            val answer = intent.getBooleanExtra(IncomingCall.EXTRA_CALL_ANSWER, false)
            intent.removeExtra(IncomingCall.EXTRA_CALL_NPUB)
            // The activity is exported: only a ring this app posted is taken at its word.
            val genuine = IncomingCall.genuine(this, callId, intent.getStringExtra(IncomingCall.EXTRA_CALL_TOKEN))
            if (genuine) callCover.open(callId, callNpub, answer)
            nativeOnCallTap(callId, callNpub, answer && genuine)
            return
        }
        intent.getStringExtra("chat_id")?.takeIf { it.isNotEmpty() }?.let { chat ->
            intent.removeExtra("chat_id")
            nativeOnNotificationTap(chat)
            return
        }
        if (intent.getBooleanExtra(EXTRA_BENCH, false)) {
            intent.removeExtra(EXTRA_BENCH)
            // A library built before the benchmark has no such call: the extra is then ignored.
            try { nativeOnBench() } catch (_: UnsatisfiedLinkError) {}
            return
        }
        intent.getStringExtra(EXTRA_DEV)?.let { steps ->
            intent.removeExtra(EXTRA_DEV)
            try { nativeOnDev(steps) } catch (_: UnsatisfiedLinkError) {}
            return
        }
        intent.getStringExtra(EXTRA_XDC)?.let { path ->
            intent.removeExtra(EXTRA_XDC)
            try { nativeOnXdc(path) } catch (_: UnsatisfiedLinkError) {}
            return
        }
        if (shared(intent)) return
        intent.takeIf { it.action == Intent.ACTION_VIEW }?.dataString?.let(Bridge::nativeOpenUrl)
    }

    /** The share sheet's files and text. Consumed, so a relaunch doesn't share them again. */
    private fun shared(intent: Intent): Boolean {
        val action = intent.action
        if (action != Intent.ACTION_SEND && action != Intent.ACTION_SEND_MULTIPLE) return false
        val uris = streams(intent, action == Intent.ACTION_SEND_MULTIPLE)
        val text = if (action == Intent.ACTION_SEND) intent.getStringExtra(Intent.EXTRA_TEXT) ?: "" else ""
        intent.action = null
        intent.removeExtra(Intent.EXTRA_STREAM)
        intent.removeExtra(Intent.EXTRA_TEXT)
        if (uris.isEmpty() && text.isEmpty()) return true
        // Off the main thread: a shared video can take a while to copy.
        val context = applicationContext
        Thread {
            val files = Picked.copy(context, uris)
            nativeOnShare(files, text)
        }.start()
        return true
    }

    @Suppress("DEPRECATION")
    private fun streams(intent: Intent, multiple: Boolean): List<Uri> =
        if (multiple) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU)
                intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri::class.java) ?: emptyList()
            else
                intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM) ?: emptyList()
        } else {
            val one = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU)
                intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            else
                intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
            listOfNotNull(one)
        }

    private fun configuration(config: Configuration) {
        val dark = config.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        val keyboard = config.keyboard == Configuration.KEYBOARD_QWERTY &&
            config.hardKeyboardHidden != Configuration.HARDKEYBOARDHIDDEN_YES
        Bridge.nativeConfiguration(resources.displayMetrics.density, dark, keyboard)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        configuration(newConfig)
    }

    private val powerSaveWatch = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = powerSave()
    }

    private fun powerSave() {
        Bridge.nativePowerSave((getSystemService(Context.POWER_SERVICE) as PowerManager).isPowerSaveMode)
    }

    /** Whether the lock screen's call wants the pictures: only while it can be seen. */
    fun callPictures(on: Boolean) = nativeCallPictures(on)

    fun callCamera(on: Boolean) = nativeCallCamera(on)

    /** On screen and uncovered: what the app shows counts as seen. */
    fun foreground(on: Boolean) = nativeForeground(on)

    fun uncovered() {
        Bridge.nativeFocus(hasWindowFocus())
        if (resumed) seen()
    }

    private fun seen() {
        nativeForeground(true)
        VectorNotificationService.clearAllMessageHistory()
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean =
        callCover.swallows(event) || super.dispatchKeyEvent(event)

    override fun dispatchGenericMotionEvent(event: MotionEvent): Boolean =
        callCover.shown || super.dispatchGenericMotionEvent(event)

    override fun onStart() {
        super.onStart()
        visible = true
        callCover.started()
        // Only the system can send this one, so it needs no exported flag.
        registerReceiver(powerSaveWatch, IntentFilter(PowerManager.ACTION_POWER_SAVE_MODE_CHANGED))
        powerSave()
        Bridge.nativeLifecycle(1)
    }

    override fun onResume() {
        super.onResume()
        callCover.refresh()
        resumed = true
        if (!callCover.shown) seen()
        io.vectorapp.ui.MiniAppHost.paused(false)
        WorkService.returned(this)
        Bridge.nativeLifecycle(2)
    }

    override fun onPause() {
        resumed = false
        Bridge.nativeLifecycle(3)
        io.vectorapp.ui.MiniAppHost.paused(true)
        nativeForeground(false)
        super.onPause()
    }

    override fun onStop() {
        callCover.stopped()
        Bridge.nativeLifecycle(4)
        visible = false
        unregisterReceiver(powerSaveWatch)
        super.onStop()
    }

    override fun onDestroy() {
        callCover.destroy()
        Bridge.nativeLifecycle(5)
        nativeDestroyed()
        super.onDestroy()
    }

    // The signer app answers through the platform's own result path.
    @Deprecated("ExternalSigner launches with startActivityForResult")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        ExternalSigner.handleActivityResult(requestCode, resultCode, data)
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (io.vectorapp.ui.MiniAppHost.onPermissionResult(requestCode, grantResults)) return
        PermissionHandler.handlePermissionResult(requestCode, grantResults)
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) callCover.refresh()
        Bridge.nativeFocus(hasFocus && !callCover.shown)
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        Bridge.nativeTrimMemory(level)
    }
}
