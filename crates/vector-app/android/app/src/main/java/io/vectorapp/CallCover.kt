package io.vectorapp

import android.annotation.SuppressLint
import android.app.KeyguardManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.ColorMatrixColorFilter
import android.graphics.Outline
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.PowerManager
import android.os.SystemClock
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import android.view.inputmethod.InputMethodManager
import android.widget.Chronometer
import android.widget.FrameLayout
import android.widget.GridLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import io.vectorapp.ui.Bridge
import io.vectorapp.ui.MiniAppHost

/**
 * A call over the lock screen. While the phone is locked this covers the whole window and shows
 * the call alone: the app runs underneath, but nothing of it can be seen, touched, typed into or
 * read by a screen reader.
 */
class CallCover(private val activity: MainActivity) {
    /** The call the window may show over the lock screen for; null is none. */
    private var callId: String? = null
    private var npub = ""
    private var answered = false
    private var cover: LinearLayout? = null
    private var started = false
    private var asked = false

    /** Their picture and ours; kept across redraws of the buttons. */
    private val pictures by lazy { Array(2) { i ->
        ImageView(activity).apply {
            scaleType = if (i == IncomingCall.PEER) ImageView.ScaleType.FIT_CENTER else ImageView.ScaleType.CENTER_CROP
            // The frames arrive blue first.
            colorFilter = ColorMatrixColorFilter(floatArrayOf(0f, 0f, 1f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 1f, 0f))
        }
    } }
    private val has = BooleanArray(2)

    val shown get() = cover != null

    private val back = object : OnBackPressedCallback(true) {
        override fun handleOnBackPressed() {}
    }

    private val watch = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (intent.action == Intent.ACTION_SCREEN_OFF) lock() else refresh()
            want()
        }
    }

    fun create() {
        // System broadcasts only, so no exported flag.
        activity.registerReceiver(watch, IntentFilter().apply {
            addAction(Intent.ACTION_SCREEN_OFF)
            addAction(Intent.ACTION_SCREEN_ON)
            addAction(Intent.ACTION_USER_PRESENT)
        })
        IncomingCall.onChange = { activity.runOnUiThread(::changed) }
        IncomingCall.onPicture = { which, bitmap -> activity.runOnUiThread { picture(which, bitmap) } }
    }

    fun destroy() {
        MiniAppHost.bar(false)
        IncomingCall.onChange = null
        IncomingCall.onPicture = null
        activity.unregisterReceiver(watch)
    }

    /** A ring this app posted was opened or answered. */
    fun open(callId: String, npub: String, answer: Boolean) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O_MR1 || IncomingCall.finished(callId)) return
        this.callId = callId
        this.npub = npub
        answered = answer
        activity.setShowWhenLocked(true)
        activity.setTurnScreenOn(true)
        refresh()
        render()
        // A process started by this tap may never hear of the call.
        activity.window.decorView.postDelayed({ IncomingCall.expire(callId) }, IncomingCall.RING_MS)
    }

    fun started() {
        started = true
        refresh()
        want()
    }

    fun stopped() {
        started = false
        lock()
        want()
    }

    /** Pictures are copied across only while a call on the cover can be seen. */
    private fun want() {
        val on = cover != null && callId != null && started && activity.getSystemService(PowerManager::class.java).isInteractive
        if (on == asked) return
        asked = on
        activity.callPictures(on)
    }

    private fun picture(which: Int, bitmap: Bitmap?) {
        pictures[which].setImageBitmap(bitmap)
        pictures[which].invalidate()
        if (has[which] != (bitmap != null)) {
            has[which] = bitmap != null
            render()
        }
    }

    private fun forgetPictures() {
        for (i in pictures.indices) {
            pictures[i].setImageBitmap(null)
            has[i] = false
        }
    }

    /** Covers before the window can next be seen. */
    fun lock() {
        if (callId != null) show()
    }

    /** Only an unlocked phone with its screen on uncovers. */
    fun refresh() {
        val locked = activity.getSystemService(KeyguardManager::class.java).isKeyguardLocked ||
            !activity.getSystemService(PowerManager::class.java).isInteractive
        if (!locked) hide() else if (callId != null) show()
    }

    private fun changed() {
        val id = callId ?: return
        if (IncomingCall.finished(id)) {
            // Covered first, if the phone is locked: letting go of the lock screen takes a few frames.
            refresh()
            callId = null
            forgetPictures()
            want()
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
                activity.setShowWhenLocked(false)
                activity.setTurnScreenOn(false)
            }
        }
        render()
        refresh()
    }

    private fun show() {
        if (cover != null) return
        val view = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setBackgroundColor(Color.rgb(10, 10, 10))
            isClickable = true
            isFocusable = true
            isFocusableInTouchMode = true
            elevation = dp(1000).toFloat()
        }
        cover = view
        MiniAppHost.bar(true)
        activity.findViewById<ViewGroup>(android.R.id.content).apply {
            clearFocus()
            descendantFocusability = ViewGroup.FOCUS_BLOCK_DESCENDANTS
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        }
        (activity.window.decorView as ViewGroup).addView(view, ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
        view.requestFocus()
        activity.getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(view.windowToken, 0)
        activity.onBackPressedDispatcher.addCallback(activity, back)
        // Unseen chats must not be marked read, and their messages still notify.
        Bridge.nativeFocus(false)
        activity.foreground(false)
        render()
        want()
    }

    private fun hide() {
        val view = cover ?: return
        cover = null
        MiniAppHost.bar(false)
        back.remove()
        (view.parent as? ViewGroup)?.removeView(view)
        activity.findViewById<ViewGroup>(android.R.id.content).apply {
            descendantFocusability = ViewGroup.FOCUS_AFTER_DESCENDANTS
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
        }
        forgetPictures()
        want()
        activity.view.requestFocus()
        activity.uncovered()
    }

    /** Keys stay with the cover; volume and headset buttons keep working. */
    fun swallows(event: KeyEvent): Boolean {
        val view = cover ?: return false
        if (KeyEvent.isMediaSessionKey(event.keyCode) || event.keyCode in SYSTEM_KEYS) return false
        view.dispatchKeyEvent(event)
        return true
    }

    @SuppressLint("SetTextI18n")
    private fun render() {
        val view = cover ?: return
        view.removeAllViews()
        pictures.forEach { (it.parent as? ViewGroup)?.removeView(it) }
        val id = callId
        val call = id?.let(IncomingCall::call)
        val video = id != null && (has[IncomingCall.PEER] || has[IncomingCall.MINE])
        val stage = FrameLayout(activity)
        view.addView(stage, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        if (has[IncomingCall.PEER]) stage.addView(pictures[IncomingCall.PEER], ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
        val top = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL or if (video) Gravity.TOP else Gravity.CENTER_VERTICAL
            if (video) setPadding(0, dp(48), 0, 0)
        }
        stage.addView(top, ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
        val avatar = call?.avatar?.takeIf { !video && it.isNotEmpty() }?.let { BitmapFactory.decodeFile(it) }
        if (avatar != null) {
            val picture = ImageView(activity).apply {
                setImageBitmap(avatar)
                scaleType = ImageView.ScaleType.CENTER_CROP
                clipToOutline = true
                outlineProvider = object : ViewOutlineProvider() {
                    override fun getOutline(v: View, outline: Outline) = outline.setOval(0, 0, v.width, v.height)
                }
            }
            top.addView(picture, LinearLayout.LayoutParams(dp(112), dp(112)).apply { bottomMargin = dp(20) })
        }
        call?.name?.takeIf { it.isNotEmpty() }?.let { top.addView(text(it, 26f, Color.WHITE)) }
        if (has[IncomingCall.MINE]) {
            stage.addView(pictures[IncomingCall.MINE], FrameLayout.LayoutParams(dp(112), dp(150), Gravity.BOTTOM or Gravity.END).apply {
                marginEnd = dp(16)
                bottomMargin = dp(16)
            })
        }

        val phase = call?.phase ?: IncomingCall.RINGING
        val ringing = id != null && phase == IncomingCall.RINGING && !answered
        if (id != null && phase == IncomingCall.ACTIVE) {
            top.addView(Chronometer(activity).apply {
                base = call?.since ?: SystemClock.elapsedRealtime()
                setTextColor(GRAY)
                textSize = 16f
                gravity = Gravity.CENTER
                start()
            })
        } else {
            val status = when {
                id == null -> Strings.t("android-call-ended", "Call ended")
                ringing -> if (call?.video == true) Strings.t("android-call-incoming-video", "Incoming video call") else Strings.t("android-call-incoming", "Incoming call")
                else -> Strings.t("android-call-connecting", "Connecting…")
            }
            top.addView(text(status, 16f, GRAY))
        }

        val row = GridLayout(activity).apply { columnCount = 2 }
        view.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) })
        if (id != null) {
            if (ringing) {
                row.addView(button(Strings.t("android-call-decline", "Decline"), RED) { IncomingCall.decline(activity, id, npub) })
                row.addView(button(Strings.t("android-call-answer", "Answer"), GREEN) {
                    answered = true
                    MainActivity.nativeOnCallTap(id, npub, true)
                    render()
                })
            } else {
                if (phase == IncomingCall.ACTIVE) {
                    CallAudioRouter.routes(activity)?.let { (now, next) ->
                        row.addView(button(routeName(now), if (now == "speaker") ON else DIM) {
                            CallAudioRouter.setRoute(activity, next)
                        })
                    }
                    if (call?.canVideo == true) {
                        row.addView(button(Strings.t("android-call-camera", "Camera"), if (call.camera) ON else DIM) { activity.callCamera(!call.camera) })
                    }
                    val muted = call?.muted == true
                    val label = if (muted) Strings.t("android-call-unmute", "Unmute") else Strings.t("android-call-mute", "Mute")
                    row.addView(button(label, if (muted) ON else DIM) { CallService.nativeSetMuted(!muted) })
                }
                val hangUp = button(Strings.t("android-call-hang-up", "Hang up"), RED) { CallService.nativeLeaveCall(false) }
                // Alone on its line, it sits in the middle.
                if (row.childCount % 2 == 0) {
                    (hangUp.layoutParams as GridLayout.LayoutParams).apply {
                        columnSpec = GridLayout.spec(GridLayout.UNDEFINED, 2)
                        setGravity(Gravity.CENTER_HORIZONTAL)
                    }
                }
                row.addView(hangUp)
            }
        }
        view.addView(button(Strings.t("android-call-unlock", "Unlock phone"), DIM) {
            activity.getSystemService(KeyguardManager::class.java).requestDismissKeyguard(activity, object : KeyguardManager.KeyguardDismissCallback() {
                override fun onDismissSucceeded() = refresh()
            })
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            topMargin = dp(24)
            bottomMargin = dp(48)
        })
    }

    private fun routeName(route: String) = when (route) {
        "speaker" -> Strings.t("android-call-speaker", "Sound: Speaker")
        "bluetooth" -> Strings.t("android-call-bluetooth", "Sound: Bluetooth")
        "headset" -> Strings.t("android-call-headset", "Sound: Headset")
        else -> Strings.t("android-call-earpiece", "Sound: Phone")
    }

    private fun text(value: String, size: Float, color: Int) = TextView(activity).apply {
        text = value
        textSize = size
        setTextColor(color)
        gravity = Gravity.CENTER
        setPadding(dp(24), dp(4), dp(24), dp(4))
    }

    private fun button(label: String, fill: Int, act: () -> Unit) = TextView(activity).apply {
        text = label
        textSize = 16f
        setTextColor(Color.WHITE)
        gravity = Gravity.CENTER
        minWidth = dp(96)
        minHeight = dp(56)
        setPadding(dp(16), dp(12), dp(16), dp(12))
        background = GradientDrawable().apply {
            cornerRadius = dp(28).toFloat()
            setColor(fill)
        }
        isClickable = true
        isFocusable = true
        setOnClickListener { act() }
        layoutParams = GridLayout.LayoutParams().apply {
            width = dp(148)
            setMargins(dp(8), dp(6), dp(8), dp(6))
        }
    }

    private fun dp(v: Int) = (v * activity.resources.displayMetrics.density).toInt()

    private companion object {
        val GRAY = Color.rgb(160, 160, 160)
        val DIM = Color.rgb(40, 40, 40)
        val ON = Color.rgb(90, 90, 90)
        val RED = Color.rgb(217, 58, 63)
        val GREEN = Color.rgb(30, 142, 90)
        val SYSTEM_KEYS = setOf(KeyEvent.KEYCODE_VOLUME_UP, KeyEvent.KEYCODE_VOLUME_DOWN, KeyEvent.KEYCODE_VOLUME_MUTE, KeyEvent.KEYCODE_CALL, KeyEvent.KEYCODE_ENDCALL)
    }
}
