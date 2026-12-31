package io.vectorapp.ui

import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.BatteryManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.view.HapticFeedbackConstants
import android.view.Surface
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import androidx.activity.OnBackPressedCallback
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import io.vectorapp.MainActivity
import java.lang.ref.WeakReference

/**
 * The JNI boundary with GPUI (crates/vector-app/vendor/gpui_android/src/bridge.rs). Everything
 * `native*` hands an event to GPUI's thread and returns; the rest is called from that thread and
 * does its UI work on the main one.
 */
object Bridge {
    init {
        System.loadLibrary("vector_app")
    }

    private val main = Handler(Looper.getMainLooper())
    private var activity = WeakReference<MainActivity>(null)
    private lateinit var context: Context

    /** Back goes to GPUI only while it has somewhere to go back to. */
    val back = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() = nativeBack()
    }

    fun attach(activity: MainActivity) {
        this.activity = WeakReference(activity)
        context = activity.applicationContext
        nativeStart(context)
        if (fillsScreen) immersive(true)
        paper(onPaper)
    }

    private var onPaper = false

    /** Dark bar icons while the app is light. */
    @JvmStatic fun paper(light: Boolean) {
        main.post {
            onPaper = light
            val window = activity.get()?.window ?: return@post
            val bars = WindowCompat.getInsetsController(window, window.decorView)
            bars.isAppearanceLightStatusBars = light
            bars.isAppearanceLightNavigationBars = light
        }
    }

    private var fillsScreen = false

    /** The status and navigation bars, hidden while a video fills the screen. */
    @JvmStatic fun immersive(on: Boolean) {
        main.post {
            fillsScreen = on
            val window = activity.get()?.window ?: return@post
            val bars = WindowCompat.getInsetsController(window, window.decorView)
            if (on) {
                bars.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                bars.hide(WindowInsetsCompat.Type.systemBars())
            } else {
                bars.show(WindowInsetsCompat.Type.systemBars())
            }
        }
    }

    private fun ui(action: (MainActivity) -> Unit) {
        main.post { activity.get()?.let(action) }
    }

    @JvmStatic external fun nativeStart(context: Context)
    @JvmStatic external fun nativeSurfaceCreated(surface: Surface)
    @JvmStatic external fun nativeSurfaceChanged(width: Int, height: Int)
    /** Returns once GPUI has stopped drawing into the surface. */
    @JvmStatic external fun nativeSurfaceDestroyed()
    /** Phase 0 down, 1 move, 2 up, 3 cancelled; `uptimeNanos` on SystemClock's uptime clock. */
    @JvmStatic external fun nativeTouch(id: Int, phase: Int, x: Float, y: Float, pressure: Float, uptimeNanos: Long)
    @JvmStatic external fun nativeKey(down: Boolean, keyCode: Int, unicode: Int, base: Int, meta: Int, repeat: Int)
    /** Pixels the system bars and cutouts cover, and the keyboard's height. */
    @JvmStatic external fun nativeInsets(top: Float, right: Float, bottom: Float, left: Float, ime: Float)
    @JvmStatic external fun nativeConfiguration(density: Float, dark: Boolean, keyboard: Boolean)
    @JvmStatic external fun nativeRefresh(hz: Float, fastest: Float)
    /** 1 started, 2 resumed, 3 paused, 4 stopped, 5 destroyed. */
    @JvmStatic external fun nativePowerSave(on: Boolean)
    @JvmStatic external fun nativeLifecycle(phase: Int)
    @JvmStatic external fun nativeFocus(focused: Boolean)
    /** A view hides all of GPUI's window: it draws one frame per call, off the screen, until told false. */
    @JvmStatic external fun nativeCovered(covered: Boolean)
    @JvmStatic external fun nativeBack()
    @JvmStatic external fun nativeTrimMemory(level: Int)
    @JvmStatic external fun nativeOpenUrl(url: String)
    /** The keyboard's copy of the focused field after its edit number `serial`, made on GPUI's state `seen`; -1 is no composing region. */
    @JvmStatic external fun nativeImeState(text: String, selStart: Int, selEnd: Int, compStart: Int, compEnd: Int, serial: Int, seen: Int)
    /** A GIF or sticker picked on the keyboard, for the focused field. */
    @JvmStatic external fun nativeImePicture(bytes: ByteArray, mime: String)
    @JvmStatic external fun nativeImeAction(action: Int)
    /** The picker for `id` closed: its files' cached copies, or null when cancelled. */
    @JvmStatic external fun nativePicked(id: Int, paths: Array<String>?)
    /** The save picker for `id` closed: the document's content:// URI, or null when cancelled. */
    @JvmStatic external fun nativeSaveTo(id: Int, uri: String?)

    /** GPUI's accessibility tree, served as virtual views of `host` (gpui_android/src/a11y.rs). */
    @JvmStatic external fun nativeA11yNode(host: View, id: Int): AccessibilityNodeInfo?
    @JvmStatic external fun nativeA11yFocus(host: View, kind: Int): AccessibilityNodeInfo?
    @JvmStatic external fun nativeA11yAction(host: View, id: Int, action: Int, arguments: Bundle?): Boolean
    @JvmStatic external fun nativeA11yHover(host: View, action: Int, x: Float, y: Float): Boolean
    @JvmStatic external fun nativeA11yRaise(host: View)
    /** Every accessibility service is off. */
    @JvmStatic external fun nativeA11yOff()

    @JvmStatic fun a11yRaise() = ui {
        val manager = it.view.context.getSystemService(Context.ACCESSIBILITY_SERVICE) as android.view.accessibility.AccessibilityManager
        // A raise queued before the last service switched off would throw: the framework refuses events while off.
        if (manager.isEnabled) nativeA11yRaise(it.view) else nativeA11yOff()
    }

    @JvmStatic fun a11yChanged() = ui {
        it.view.sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED)
    }

    @JvmStatic fun moving(hz: Float) = ui { it.view.moving(hz) }

    /** What slows a phone down, for the performance report. */
    @JvmStatic fun powerState(): String {
        val power = context.getSystemService(Context.POWER_SERVICE) as PowerManager
        val battery = context.getSystemService(Context.BATTERY_SERVICE) as BatteryManager
        val heat = if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) "unknown" else when (power.currentThermalStatus) {
            PowerManager.THERMAL_STATUS_NONE -> "none"
            PowerManager.THERMAL_STATUS_LIGHT -> "light"
            PowerManager.THERMAL_STATUS_MODERATE -> "moderate"
            PowerManager.THERMAL_STATUS_SEVERE -> "severe"
            else -> "critical"
        }
        val saver = if (power.isPowerSaveMode) "on" else "off"
        val plugged = if (battery.isCharging) "charging" else "not charging"
        val level = battery.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
        return "battery saver $saver, $plugged at $level%, thermal throttling $heat"
    }

    @JvmStatic fun showKeyboard() = ui { it.view.showKeyboard() }

    /** The system back gesture gives way on the left edge from `top` to `bottom`, GPUI's pixels. */
    @JvmStatic fun claimLeft(top: Float, bottom: Float) = ui { it.view.claimLeft(top to bottom) }

    @JvmStatic fun releaseLeft() = ui { it.view.claimLeft(null) }

    @JvmStatic fun hideKeyboard() = ui { it.view.hideKeyboard() }

    /** 0 a press and hold taken, 1 an item lifted, 2 a small confirmation. Follows the system's touch feedback setting. */
    @JvmStatic fun haptic(kind: Int) = ui {
        val constant = when (kind) {
            0 -> HapticFeedbackConstants.LONG_PRESS
            1 -> if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.GESTURE_START else HapticFeedbackConstants.VIRTUAL_KEY
            else -> if (Build.VERSION.SDK_INT >= 27) HapticFeedbackConstants.KEYBOARD_PRESS else HapticFeedbackConstants.VIRTUAL_KEY
        }
        it.view.performHapticFeedback(constant)
    }

    @JvmStatic fun setBackEnabled(enabled: Boolean) {
        main.post { back.isEnabled = enabled }
    }

    @JvmStatic fun finish() = ui { it.finish() }

    @JvmStatic fun moveToBack() = ui { it.moveTaskToBack(true) }

    @JvmStatic fun pickFiles(id: Int, multiple: Boolean, extensions: Array<String>) {
        main.post {
            val activity = activity.get()
            if (activity == null) nativePicked(id, null) else activity.pickFiles(id, multiple, extensions)
        }
    }

    @JvmStatic fun pickFolder(id: Int) {
        main.post {
            val activity = activity.get()
            if (activity == null) nativePicked(id, null) else activity.pickFolder(id)
        }
    }

    @JvmStatic fun saveFile(id: Int, name: String) {
        main.post {
            val activity = activity.get()
            if (activity == null) nativeSaveTo(id, null) else activity.saveFile(id, name)
        }
    }

    @JvmStatic fun openUrl(url: String) = ui {
        try {
            it.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: ActivityNotFoundException) {
        }
    }

    /** A file in the app that takes its type, through the app's FileProvider. */
    @JvmStatic fun openFile(path: String) = ui { io.vectorapp.VectorFiles.openFile(it, path) }

    @JvmStatic fun setClipboard(text: String) {
        main.post {
            context.getSystemService(ClipboardManager::class.java)
                ?.setPrimaryClip(ClipData.newPlainText(null, text))
        }
    }

    @JvmStatic fun getClipboard(): String? {
        val clip = context.getSystemService(ClipboardManager::class.java)?.primaryClip ?: return null
        if (clip.itemCount == 0) return null
        return clip.getItemAt(0).coerceToText(context)?.toString()
    }

    /** GPUI's field, numbered `revision`; -1 is no composing region. */
    @JvmStatic fun setTextState(text: String, selStart: Int, selEnd: Int, compStart: Int, compEnd: Int, revision: Int) =
        ui { it.view.setTextState(text, selStart, selEnd, compStart, compEnd, revision) }

    @JvmStatic fun newField(serial: Int) = ui { it.view.newField(serial) }

    /** The focused field's keyboard, packed: bit 0 autocorrect, bit 1 suggestions, bits 2-3 caps, 4-7 action. */
    @JvmStatic fun setInputOptions(options: Int) = ui { it.view.setInputOptions(options) }
}
