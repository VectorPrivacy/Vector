package io.vectorapp.ui

import android.Manifest
import android.annotation.SuppressLint
import android.app.AlertDialog
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.graphics.Outline
import android.graphics.Rect
import android.net.Uri
import android.net.http.SslError
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import android.view.Gravity
import android.view.MotionEvent
import android.view.PixelCopy
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewOutlineProvider
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.view.animation.AccelerateInterpolator
import android.view.animation.DecelerateInterpolator
import android.webkit.ConsoleMessage
import android.webkit.JavascriptInterface
import android.webkit.PermissionRequest
import android.webkit.RenderProcessGoneDetail
import android.webkit.ServiceWorkerClient
import android.webkit.ServiceWorkerController
import android.webkit.SslErrorHandler
import android.webkit.JsPromptResult
import android.webkit.JsResult
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.EditText
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import androidx.core.graphics.Insets
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import io.vectorapp.MainActivity
import java.io.ByteArrayInputStream
import java.lang.ref.WeakReference
import kotlin.math.abs
import kotlin.math.min
import kotlin.math.roundToInt

/**
 * Mini Apps and the link-card player, each a WebView laid over GPUI's surface
 * (crates/vector-app/src/miniapp/host_android.rs). A Mini App's files come from Rust through
 * [WebViewClient.shouldInterceptRequest]; nothing else reaches the network. One page at a time.
 */
object MiniAppHost {
    private const val TAG = "vector"
    private const val PLAYER = "player"
    private const val PERMISSIONS = 9879
    private const val CROSSFADE_MS = 140L
    private const val REVEAL_LATEST_MS = 1500L
    private const val REDRAW_LATEST_MS = 300L
    private const val COVERED_MS = 250L
    /** A page over all of Vector this long lets its window rest, up to date for when the page leaves. */
    private const val REST_AFTER_MS = 1000L
    private const val REST_BEAT_MS = 500L
    private val PLAYER_FRAMES = setOf("www.youtube-nocookie.com", "w.soundcloud.com")

    private val main = Handler(Looper.getMainLooper())

    /** Opens a WebView on the main thread; a device with no WebView installed or enabled refuses it. */
    private fun post(block: () -> Unit) = main.post {
        try {
            block()
        } catch (e: android.util.AndroidRuntimeException) {
            Log.w("vector", "No WebView: ${e.message}")
        }
    }
    private var activity = WeakReference<MainActivity>(null)

    private class Page(
        val label: String,
        val host: String?,
        val origin: String,
        val frame: FrameLayout,
        val web: WebView,
        val farewell: String,
    ) {
        var leaving = false
        var custom: View? = null
        /** Vector's way in over it; the player has none. */
        var tab: EdgeTab? = null
        /** The overlay is open over it: the page sleeps with its frame hidden. */
        var overlay = false
        /** The page as the overlay opened over it, in memory alone unless it is saved. */
        @Volatile var shot: Bitmap? = null
        /** The overlay has drawn, and the page's picture is taken: the page may step aside. */
        var drawn = false
        var shotTaken = false
        /** This opening's give-up timer: an earlier one must not end a later wait early. */
        var latest: Runnable? = null
        /** Minimised: the page sleeps behind Vector, whose Now Playing Bar brings it back. */
        var parked = false
        var pendingPermission: PermissionRequest? = null
        private var playedMs = 0L
        private var since = SystemClock.elapsedRealtime()

        /** Time in front of the player, asleep or away not counted. */
        fun played() = playedMs + if (since > 0) SystemClock.elapsedRealtime() - since else 0

        fun sleep() {
            web.onPause()
            playedMs = played()
            since = 0
        }

        fun wake() {
            web.onResume()
            if (since == 0L) since = SystemClock.elapsedRealtime()
        }
    }

    @Volatile private var page: Page? = null

    /** The SoundCloud widget, playing under the app's own player: attached, never seen. */
    private var headless: Pair<String, WebView>? = null
    /** A link card's video over GPUI's surface, where the window punches its hole. */
    private var inline: Pair<Passthrough, WebView>? = null
    private const val INLINE = "inline"
    /** The overlay opens without its picture sooner than keep a tap waiting. */
    private const val SHOT_WAIT_MS = 250L
    /** YouTube may not play out of sight: the player's own pause, as the app sends it. */
    private const val PAUSE_INLINE = """(function(){var f=document.querySelector('iframe');if(f)f.contentWindow.postMessage('{"event":"command","func":"pauseVideo","args":""}','https://www.youtube-nocookie.com')})()"""

    /** Filled by Rust's `nativeServe`. */
    class Served {
        var status = 200
        var reason = "OK"
        var headers: Array<String> = emptyArray()
        var body: ByteArray = ByteArray(0)

        @Suppress("unused")
        fun set(status: Int, reason: String, headers: Array<String>, body: ByteArray) {
            this.status = status
            this.reason = reason
            this.headers = headers
            this.body = body
        }
    }

    private val back = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() {
            val p = page?.takeIf { !it.overlay } ?: return
            val custom = p.custom
            if (custom != null) {
                p.web.webChromeClient?.onHideCustomView()
                return
            }
            // Back steps out of an app without ending it; the bar's ✕ or the overlay's Quit does.
            if (p.host != null) minimise(p) else leave(p)
        }
    }

    fun attach(activity: MainActivity) {
        this.activity = WeakReference(activity)
        activity.onBackPressedDispatcher.addCallback(activity, back)
    }

    /**
     * A Mini App's service worker fetches past the page's client: held to the same rules. Set just
     * before the first page rather than at launch, as it loads the whole WebView engine.
     */
    private val workers by lazy {
        ServiceWorkerController.getInstance().setServiceWorkerClient(object : ServiceWorkerClient() {
            override fun shouldInterceptRequest(request: WebResourceRequest): WebResourceResponse? {
                val p = page ?: return blocked()
                if (p.host == null) return null
                return intercept(p, request)
            }
        })
    }

    private var hides = false
    private var resting = false

    private val beat = object : Runnable {
        override fun run() {
            resting = true
            Bridge.nativeCovered(true)
            main.postDelayed(this, REST_BEAT_MS)
        }
    }

    /** Looks before every draw, so whatever moves the page away has Vector drawing again. */
    private val watch = ViewTreeObserver.OnPreDrawListener { cover(); true }

    private fun cover() {
        val p = page?.takeIf { !it.overlay && !it.parked && !it.leaving }
        val under = activity.get()?.view
        val now = p != null && under != null && p.frame.run {
            visibility == View.VISIBLE && alpha == 1f && translationY == 0f && width >= under.width && height >= under.height
        }
        if (now == hides) return
        hides = now
        main.removeCallbacks(beat)
        if (now) {
            main.postDelayed(beat, REST_AFTER_MS)
        } else if (resting) {
            resting = false
            Bridge.nativeCovered(false)
        }
    }

    fun paused(paused: Boolean) { main.post {
        main.removeCallbacks(beat)
        if (!paused && hides) main.postDelayed(beat, if (resting) 0 else REST_AFTER_MS)
        inline?.second?.let {
            if (paused) {
                it.evaluateJavascript(PAUSE_INLINE, null)
                it.onPause()
            } else {
                it.onResume()
            }
        }
        val p = page ?: return@post
        if (paused) p.sleep() else if (!p.parked && !p.overlay) p.wake()
    } }

    /** A dialog is a window of its own, which would stand over a call's lock screen. */
    private val dialogs = mutableListOf<AlertDialog>()
    private var barred = false

    /** While a call covers a locked phone, no page may put a window over it. */
    fun bar(on: Boolean) {
        barred = on
        if (on) dialogs.toList().forEach { it.dismiss() }
    }

    /** Shows `dialog`, calling `closed` once it is gone, however it went. */
    private fun show(dialog: AlertDialog.Builder, closed: () -> Unit) {
        val shown = dialog.create()
        shown.setOnDismissListener {
            dialogs.remove(shown)
            closed()
        }
        dialogs.add(shown)
        shown.show()
    }

    /** A page's alert, confirm and prompt, as dialogs that can be taken down. */
    private open class Dialogs : WebChromeClient() {
        override fun onJsAlert(view: WebView, url: String?, message: String?, result: JsResult) = question(view, message, result, null, false)
        override fun onJsConfirm(view: WebView, url: String?, message: String?, result: JsResult) = question(view, message, result, null, true)
        override fun onJsPrompt(view: WebView, url: String?, message: String?, value: String?, result: JsPromptResult) =
            question(view, message, result, EditText(view.context).apply { setText(value) }, true)

        private fun question(view: WebView, message: String?, result: JsResult, field: EditText?, cancel: Boolean): Boolean {
            val act = activity.get()
            if (act == null || barred) {
                result.cancel()
                return true
            }
            var answered = false
            val dialog = AlertDialog.Builder(act).setMessage(message).setView(field).setPositiveButton(android.R.string.ok) { _, _ ->
                answered = true
                if (field != null) (result as JsPromptResult).confirm(field.text.toString()) else result.confirm()
            }
            if (cancel) dialog.setNegativeButton(android.R.string.cancel, null)
            show(dialog) { if (!answered) result.cancel() }
            return true
        }
    }

    fun onPermissionResult(code: Int, results: IntArray): Boolean {
        if (code != PERMISSIONS) return false
        val p = page ?: return true
        val req = p.pendingPermission ?: return true
        p.pendingPermission = null
        if (results.isNotEmpty() && results.all { it == PackageManager.PERMISSION_GRANTED }) req.grant(req.resources) else req.deny()
        return true
    }

    @JvmStatic fun open(label: String, host: String, url: String, init: String, farewell: String, title: String) { post {
        val act = activity.get()
        if (act == null) {
            nativeClosed(label)
            return@post
        }
        page?.let { if (it.label == label) { restore(it); return@post } else drop(it, farewell = true) }
        try {
            val web = miniAppView(act, label, host, init)
            val frame = FrameLayout(act).apply {
                setBackgroundColor(Color.BLACK)
                contentDescription = title
                addView(web, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
            }
            val p = Page(label, host, "http://$host", frame, web, farewell)
            p.tab = EdgeTab(act) { openOverlay(p) }.also {
                it.unread(unread)
                it.mic(if (micOf == label) mic else 0)
                frame.addView(it)
            }
            mount(act, p, slide = true)
            immersive(act, true)
            web.loadUrl(url)
        } catch (e: Exception) {
            Log.e(TAG, "Mini App view failed", e)
            nativeFailed(label, e.message ?: e.toString())
        }
    } }

    @JvmStatic fun player(url: String, title: String, shim: String, ratio: String) { post {
        val act = activity.get() ?: return@post
        val current = page
        if (current != null && current.label == PLAYER) {
            current.web.loadUrl(url)
            show(current)
            return@post
        }
        current?.let { drop(it, farewell = true) }
        val origin = Uri.parse(url).let { "${it.scheme}://${it.authority}" }
        val web = playerView(act, origin, shim)
        val frame = FrameLayout(act).apply {
            setBackgroundColor(0xCC000000.toInt())
            contentDescription = title
            isClickable = true
        }
        val p = Page(PLAYER, null, origin, frame, web, "")
        p.leaving = true
        frame.setOnClickListener { drop(p, farewell = false) }
        frame.addOnLayoutChangeListener { v, _, _, _, _, _, _, _, _ ->
            val w = min(v.width, (v.height * 0.9f / (ratio.toFloatOrNull() ?: 0.5625f)).roundToInt())
            val h = (w * (ratio.toFloatOrNull() ?: 0.5625f)).roundToInt()
            val lp = web.layoutParams as FrameLayout.LayoutParams
            if (lp.width != w || lp.height != h) {
                lp.width = w
                lp.height = h
                web.post { web.layoutParams = lp }
            }
        }
        frame.addView(web, FrameLayout.LayoutParams(1, 1, Gravity.CENTER))
        mount(act, p, slide = false)
        web.loadUrl(url)
    } }

    @JvmStatic fun headless(label: String, url: String, shim: String) { post {
        val act = activity.get() ?: return@post
        headless?.takeIf { it.first == label }?.let {
            it.second.loadUrl(url)
            return@post
        }
        dropHeadless()
        val origin = Uri.parse(url).let { "${it.scheme}://${it.authority}" }
        val web = base(act)
        web.settings.domStorageEnabled = false
        web.alpha = 0f
        web.isFocusable = false
        web.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        web.addJavascriptInterface(object {
            @JavascriptInterface
            fun postMessage(body: String) = nativeIpc(label, body)
        }, "ipc")
        val early = startScript(web, shim, origin)
        web.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val u = request.url
                val same = "${u.scheme}://${u.authority}" == origin
                val frame = u.scheme == "https" && u.host in PLAYER_FRAMES
                return !(same || (frame && !request.isForMainFrame))
            }

            override fun onPageStarted(view: WebView, url: String?, favicon: android.graphics.Bitmap?) {
                if (!early) view.evaluateJavascript(shim, null)
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                if (headless?.second === view) dropHeadless()
                return true
            }
        }
        val root = act.findViewById<ViewGroup>(android.R.id.content)
        root.addView(web, 0, FrameLayout.LayoutParams(1, 1))
        headless = label to web
        web.loadUrl(url)
    } }

    @JvmStatic fun inline(url: String, shim: String) { post {
        val act = activity.get() ?: return@post
        inline?.let {
            it.second.loadUrl(url)
            return@post
        }
        val origin = Uri.parse(url).let { "${it.scheme}://${it.authority}" }
        val web = base(act)
        web.settings.domStorageEnabled = false
        web.addJavascriptInterface(object {
            @JavascriptInterface
            fun postMessage(body: String) = nativeIpc(INLINE, body)
        }, "ipc")
        val early = startScript(web, shim, origin)
        web.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val u = request.url
                val same = "${u.scheme}://${u.authority}" == origin
                val frame = u.scheme == "https" && u.host in PLAYER_FRAMES
                if (!(same || frame) && request.hasGesture()) nativeBrowse(u.toString())
                return !(same || (frame && !request.isForMainFrame))
            }

            override fun onPageStarted(view: WebView, url: String?, favicon: android.graphics.Bitmap?) {
                if (!early) view.evaluateJavascript(shim, null)
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                if (inline?.second === view) dropInline()
                return true
            }
        }
        val clip = Passthrough(act) { act.view }
        clip.shown = false
        clip.clipChildren = true
        clip.addView(web, FrameLayout.LayoutParams(1, 1))
        val root = act.findViewById<ViewGroup>(android.R.id.content)
        root.addView(clip, root.indexOfChild(act.view) + 1, FrameLayout.LayoutParams(1, 1))
        inline = clip to web
        web.loadUrl(url)
        placed?.let { it() }
    } }

    /** The last placement, for a player created after the window drew its hole. */
    private var placed: (() -> Unit)? = null

    /** Where the frame drew the hole: the video's whole bounds and the part shown, in pixels. */
    @JvmStatic fun place(shown: Boolean, x: Int, y: Int, w: Int, h: Int, cx: Int, cy: Int, cw: Int, ch: Int) { main.post {
        placed = { applyPlace(shown, x, y, w, h, cx, cy, cw, ch) }
        applyPlace(shown, x, y, w, h, cx, cy, cw, ch)
    } }

    private fun applyPlace(shown: Boolean, x: Int, y: Int, w: Int, h: Int, cx: Int, cy: Int, cw: Int, ch: Int) {
        val (clip, web) = inline ?: return
        if (!shown || cw <= 0 || ch <= 0) {
            if (clip.shown) main.postDelayed(pauseHidden, HIDDEN_PAUSE_MS)
            clip.shown = false
            return
        }
        val lp = clip.layoutParams as FrameLayout.LayoutParams
        if (lp.width != cw || lp.height != ch) {
            lp.width = cw
            lp.height = ch
            clip.layoutParams = lp
        }
        val moved = clip.translationX != cx.toFloat() || clip.translationY != cy.toFloat()
        clip.translationX = cx.toFloat()
        clip.translationY = cy.toFloat()
        val round = if (cx == x && cy == y && cw == w && ch == h) 4f * clip.resources.displayMetrics.density else 0f
        if (clip.round != round) {
            clip.round = round
            clip.clipToOutline = round > 0f
            clip.invalidateOutline()
        }
        val wp = web.layoutParams as FrameLayout.LayoutParams
        if (wp.width != w || wp.height != h) {
            wp.width = w
            wp.height = h
            web.layoutParams = wp
        }
        web.translationX = (x - cx).toFloat()
        web.translationY = (y - cy).toFloat()
        main.removeCallbacks(pauseHidden)
        clip.shown = true
        if (moved) uncover(clip)
    }

    /** YouTube may not play unseen: a player nothing has shown for a moment pauses. */
    private val pauseHidden = Runnable {
        inline?.let { (clip, web) -> if (!clip.shown) web.evaluateJavascript(PAUSE_INLINE, null) }
    }
    private const val HIDDEN_PAUSE_MS = 500L

    private fun dropInline() {
        val (clip, web) = inline ?: return
        inline = null
        (clip.parent as? ViewGroup)?.removeView(clip)
        web.destroy()
        nativeClosed(INLINE)
    }

    /** Taps go to the video; a vertical drag is the list's, handed to GPUI's view. */
    private class Passthrough(act: MainActivity, val target: () -> View?) : FrameLayout(act) {
        var round = 0f
        /** Hidden by transparency, not visibility: a WebView taken off screen drops its video's frames. */
        var shown = true
            set(v) {
                field = v
                alpha = if (v) 1f else 0f
            }

        override fun dispatchTouchEvent(ev: MotionEvent): Boolean = shown && super.dispatchTouchEvent(ev)
        private val slop = ViewConfiguration.get(act).scaledTouchSlop
        private var downX = 0f
        private var downY = 0f
        private var downAt = 0L
        private var stolen = false

        init {
            outlineProvider = object : ViewOutlineProvider() {
                override fun getOutline(view: View, outline: Outline) = outline.setRoundRect(0, 0, view.width, view.height, round)
            }
        }

        override fun onInterceptTouchEvent(ev: MotionEvent): Boolean {
            when (ev.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    downX = ev.rawX
                    downY = ev.rawY
                    downAt = ev.downTime
                    stolen = false
                }
                MotionEvent.ACTION_MOVE -> {
                    val dy = abs(ev.rawY - downY)
                    if (!stolen && dy > slop && dy > abs(ev.rawX - downX)) {
                        stolen = true
                        val down = MotionEvent.obtain(downAt, ev.eventTime, MotionEvent.ACTION_DOWN, downX, downY, 0)
                        forward(down, raw = true)
                        down.recycle()
                        return true
                    }
                }
            }
            return false
        }

        override fun onTouchEvent(ev: MotionEvent): Boolean {
            if (stolen) forward(ev, raw = false)
            return true
        }

        private fun forward(ev: MotionEvent, raw: Boolean) {
            val t = target() ?: return
            val at = IntArray(2)
            t.getLocationOnScreen(at)
            val e = MotionEvent.obtain(ev)
            if (raw) e.setLocation(ev.x - at[0], ev.y - at[1]) else e.setLocation(ev.rawX - at[0], ev.rawY - at[1])
            t.dispatchTouchEvent(e)
            e.recycle()
        }
    }

    private fun dropHeadless() {
        val (label, web) = headless ?: return
        headless = null
        (web.parent as? ViewGroup)?.removeView(web)
        web.destroy()
        nativeClosed(label)
    }

    @JvmStatic fun focus(label: String, navigate: String?) { main.post {
        val p = page?.takeIf { it.label == label } ?: return@post
        if (navigate != null) p.web.loadUrl(navigate)
        show(p)
    } }

    @JvmStatic fun eval(label: String, js: String) { main.post {
        if (label == INLINE) {
            inline?.second?.evaluateJavascript(js, null)
            return@post
        }
        headless?.takeIf { it.first == label }?.let {
            it.second.evaluateJavascript(js, null)
            return@post
        }
        val p = page?.takeIf { it.label == label } ?: return@post
        p.web.evaluateJavascript(js, null)
    } }

    @JvmStatic fun close(label: String) { main.post {
        if (label == INLINE) dropInline() else if (headless?.first == label) dropHeadless() else page?.takeIf { it.label == label }?.let(::leave)
    } }

    @JvmStatic fun destroy(label: String) { main.post {
        if (label == INLINE) dropInline() else if (headless?.first == label) dropHeadless() else page?.takeIf { it.label == label }?.let { drop(it, farewell = false) }
    } }

    /**
     * The window isn't composited where the last layout found only GPUI's SurfaceView, and moving a
     * view by transform lays nothing out: it says so itself, or stays cut off there.
     */
    private fun uncover(view: View) {
        view.parent?.requestTransparentRegion(view)
    }

    private var cutout = Insets.NONE

    /** A Mini App's page stays clear of the camera's cutout; its frame's black fills in around it. */
    fun clear(cut: Insets) {
        cutout = cut
        page?.let(::clear)
    }

    private fun clear(p: Page) {
        if (p.host != null) p.frame.setPadding(cutout.left, cutout.top, cutout.right, cutout.bottom)
    }

    private fun mount(act: MainActivity, p: Page, slide: Boolean) {
        clear(p)
        val root = act.findViewById<ViewGroup>(android.R.id.content)
        root.addView(p.frame, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        root.viewTreeObserver.removeOnPreDrawListener(watch)
        root.viewTreeObserver.addOnPreDrawListener(watch)
        page = p
        back.isEnabled = true
        if (slide) {
            p.frame.translationY = root.height.toFloat()
            p.frame.animate().translationY(0f).setDuration(280).setInterpolator(DecelerateInterpolator())
                .setUpdateListener { uncover(p.frame) }.start()
        } else {
            p.frame.alpha = 0f
            p.frame.animate().alpha(1f).setDuration(160).start()
        }
        p.web.requestFocus()
    }

    /** The tab opens Vector's overlay in GPUI's window; the page sleeps behind it until it closes. */
    private fun openOverlay(p: Page) {
        val act = activity.get() ?: return
        if (p.parked || p.overlay) return
        p.overlay = true
        p.drawn = false
        p.shotTaken = false
        cover()
        p.tab?.seen()
        // Back stays ours until the overlay is drawn: nothing shown yet is there to step out of.
        nativeOverlay(p.label, true)
        shoot(act, p) {
            if (page !== p || !p.overlay) return@shoot
            p.shotTaken = true
            // The bars stay hidden: showing them rebuilds the window's surface, a black flash.
            p.sleep()
            act.view?.requestFocus()
            reveal(p)
        }
        // A window that never says it drew must not leave the game stuck on top.
        p.latest?.let(main::removeCallbacks)
        val latest = Runnable {
            if (p.overlay) {
                p.drawn = true
                reveal(p)
            }
        }
        p.latest = latest
        main.postDelayed(latest, REVEAL_LATEST_MS)
    }

    @JvmStatic fun overlayShown(label: String) { main.post {
        val p = page?.takeIf { it.label == label && it.overlay } ?: return@post
        p.drawn = true
        reveal(p)
    } }

    /** The page holds its last picture until the overlay is drawn, so Vector never shows between. */
    private fun reveal(p: Page) {
        if (page !== p || !p.overlay || !p.drawn || !p.shotTaken) return
        if (p.frame.visibility != View.VISIBLE) return
        back.isEnabled = false
        p.frame.animate().alpha(0f).setDuration(CROSSFADE_MS).setUpdateListener { uncover(p.frame) }
            .withEndAction {
                // Not GONE: a page kept in layout has its picture back sooner.
                p.frame.visibility = View.INVISIBLE
                p.frame.alpha = 1f
            }.start()
    }

    /** What the page shows now, for the overlay's screenshot: it sleeps behind the overlay. Read
     *  back from the window, as a WebGL page draws nothing into a view's own canvas. */
    private fun shoot(act: MainActivity, p: Page, then: () -> Unit) {
        val w = p.web
        var waiting = true
        fun go(shot: Bitmap?) {
            if (!waiting) return
            waiting = false
            p.shot = shot
            p.tab?.visibility = View.VISIBLE
            then()
        }
        if (w.width <= 0 || w.height <= 0) return go(null)
        main.postDelayed({ go(null) }, SHOT_WAIT_MS)
        p.tab?.visibility = View.INVISIBLE
        // By the second frame, the one without the tab has been handed over to draw.
        w.postOnAnimation { w.postOnAnimation {
            if (waiting) try {
                val at = IntArray(2)
                w.getLocationInWindow(at)
                val shot = Bitmap.createBitmap(w.width, w.height, Bitmap.Config.ARGB_8888)
                val area = Rect(at[0], at[1], at[0] + w.width, at[1] + w.height)
                PixelCopy.request(act.window, area, shot, { r ->
                    if (r != PixelCopy.SUCCESS) Log.w(TAG, "overlay shot failed: $r")
                    go(shot.takeIf { r == PixelCopy.SUCCESS })
                }, main)
            } catch (e: Exception) {
                Log.w(TAG, "overlay shot failed", e)
                go(null)
            }
        } }
    }

    /** Writes the page's picture to `path`, off the main thread. */
    @JvmStatic fun saveShot(label: String, path: String): Boolean {
        val shot = page?.takeIf { it.label == label }?.shot ?: return false
        return try {
            java.io.File(path).outputStream().use { shot.compress(Bitmap.CompressFormat.PNG, 100, it) }
        } catch (e: Exception) {
            Log.w(TAG, "screenshot not saved", e)
            false
        }
    }

    /** The host's own question over a game, which its page can't reach: answered once, by [nativeAnswer]. */
    @JvmStatic fun ask(label: String, title: String, text: String, yes: String, no: String) { main.post {
        val act = activity.get()
        if (act == null || barred || page?.label != label) {
            nativeAnswer(label, false)
            return@post
        }
        var answered = false
        fun answer(said: Boolean) {
            if (!answered) {
                answered = true
                nativeAnswer(label, said)
            }
        }
        val dialog = AlertDialog.Builder(act)
            .setTitle(title)
            .setMessage(text)
            .setPositiveButton(yes) { _, _ -> answer(true) }
            .setNegativeButton(no) { _, _ -> answer(false) }
        show(dialog) { answer(false) }
    } }

    private var card: View? = null

    /** A note over game `label`'s page with an Unmute, which the page can't press. Gone by itself. */
    @JvmStatic fun voiceCard(label: String, title: String, body: String, button: String) { main.post {
        val p = page?.takeIf { it.label == label && !it.overlay && !it.parked } ?: return@post
        val ctx = p.frame.context
        val dp = { v: Int -> (v * ctx.resources.displayMetrics.density).roundToInt() }
        fun line(words: String, size: Float, colour: Int) = TextView(ctx).apply {
            text = words
            textSize = size
            setTextColor(colour)
        }
        val words = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(line(title, 14f, Color.WHITE))
            if (body.isNotEmpty()) addView(line(body, 12f, Color.rgb(0xcf, 0xcf, 0xcf)))
        }
        val note = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(14), dp(8), dp(8), dp(8))
            background = GradientDrawable().apply {
                setColor(Color.argb(0xf2, 0x10, 0x12, 0x14))
                cornerRadius = dp(14).toFloat()
                setStroke(dp(1), Color.argb(0x26, 0xff, 0xff, 0xff))
            }
            elevation = dp(8).toFloat()
        }
        val unmute = Button(ctx).apply {
            text = button
            isAllCaps = false
            setTextColor(Color.BLACK)
            background = GradientDrawable().apply {
                setColor(Color.rgb(0x59, 0xfc, 0xb3))
                cornerRadius = dp(10).toFloat()
            }
            setOnClickListener {
                (note.parent as? ViewGroup)?.removeView(note)
                nativeVoiceUnmute(label)
                p.web.requestFocus()
            }
        }
        note.addView(words)
        note.addView(unmute, LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, dp(40)).apply { marginStart = dp(14) })
        (card?.parent as? ViewGroup)?.removeView(card)
        card = note
        p.frame.addView(note, FrameLayout.LayoutParams(FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply { topMargin = dp(16) })
        main.postDelayed({ (note.parent as? ViewGroup)?.removeView(note) }, 10_000)
    } }

    @JvmStatic external fun nativeVoiceUnmute(label: String)

    /** A message slides out of the page's edge tab; a tap opens the overlay on its chat. */
    @JvmStatic fun toast(label: String, title: String, body: String, face: IntArray, width: Int) {
        val picture = if (width > 0) Bitmap.createBitmap(face, width, face.size / width, Bitmap.Config.ARGB_8888) else null
        post {
            page?.takeIf { it.label == label && !it.overlay && !it.parked }?.tab?.message(title, body, picture)
        }
    }

    private var unread = false
    private var mic = 0
    private var micOf = ""

    /** The voice party of game `label`, on its edge tab. */
    @JvmStatic fun mic(label: String, state: Int) { main.post {
        micOf = label
        mic = state
        page?.takeIf { it.label == label }?.tab?.mic(state)
    } }

    /** Whether anything is unread in Vector: the edge tab's colour. */
    @JvmStatic fun unread(any: Boolean) { main.post {
        unread = any
        page?.tab?.unread(any)
    } }

    @JvmStatic fun overlayClosed(label: String) { post {
        val p = page?.takeIf { it.label == label && it.overlay } ?: return@post
        p.overlay = false
        p.shot = null
        if (p.parked) restore(p) else uncurtain(p)
    } }

    /** The overlay closed onto Vector: the page, already out of sight, stays there minimised. */
    @JvmStatic fun overlayParked(label: String) { post {
        val p = page?.takeIf { it.label == label && it.overlay && !it.leaving } ?: return@post
        p.overlay = false
        p.shot = null
        p.frame.animate().cancel()
        p.frame.visibility = View.GONE
        p.frame.alpha = 1f
        p.frame.translationY = (p.frame.parent as? ViewGroup)?.height?.toFloat() ?: 0f
        aside(p)
    } }

    /**
     * The page fades back in over the overlay as it closes, once it has something to draw.
     * The overlay stays under it until then, so Vector never shows between.
     */
    private fun uncurtain(p: Page) {
        p.frame.animate().cancel()
        if (p.frame.visibility != View.VISIBLE) p.frame.alpha = 0f
        p.frame.visibility = View.VISIBLE
        p.frame.bringToFront()
        p.wake()
        back.isEnabled = true
        p.web.requestFocus()
        var waiting = true
        val fade = Runnable {
            if (!waiting || page !== p || p.overlay || p.leaving) return@Runnable
            waiting = false
            p.frame.animate().alpha(1f).setDuration(CROSSFADE_MS).setUpdateListener { uncover(p.frame) }
                // The animator ends on the UI thread's clock, ahead of the screen on a slow frame.
                // The overlay is hidden under the page by then, so dropping it late costs nothing.
                .withEndAction {
                    main.postDelayed({ if (page === p && !p.overlay) nativeOverlay(p.label, false) }, COVERED_MS)
                }.start()
        }
        p.web.postVisualStateCallback(0, object : WebView.VisualStateCallback() {
            override fun onComplete(requestId: Long) = fade.run()
        })
        main.postDelayed(fade, REDRAW_LATEST_MS)
    }

    private fun show(p: Page) {
        if (p.parked) return restore(p)
        p.frame.bringToFront()
        p.web.requestFocus()
    }

    /** The app steps aside, paused, so its chat can be used: Vector's Now Playing Bar brings it back. */
    private fun minimise(p: Page) {
        if (p.parked) return
        val root = p.frame.parent as? ViewGroup ?: return
        p.frame.animate().translationY(root.height.toFloat()).setDuration(220)
            .setInterpolator(AccelerateInterpolator())
            .withEndAction { p.frame.visibility = View.GONE }.start()
        aside(p)
    }

    private fun aside(p: Page) {
        back.isEnabled = false
        p.sleep()
        p.parked = true
        cover()
        activity.get()?.let {
            immersive(it, false)
            it.view?.requestFocus()
        }
        nativeParked(p.label, p.played())
    }

    private fun restore(p: Page) {
        val act = activity.get() ?: return
        // The bar goes once the app covers it, not while the page beneath is still in view.
        if (p.parked) main.postDelayed({ if (!p.parked) nativeParked(p.label, -1) }, 280)
        p.parked = false
        p.frame.animate().cancel()
        p.frame.visibility = View.VISIBLE
        p.frame.bringToFront()
        p.frame.alpha = 1f
        p.frame.animate().translationY(0f).setDuration(260).setInterpolator(DecelerateInterpolator())
            .setUpdateListener { uncover(p.frame) }
            // Hiding the bars rebuilds Vector's surface, black for a moment: under the page, unseen.
            .withEndAction { if (page === p && !p.parked) immersive(act, true) }.start()
        p.wake()
        back.isEnabled = true
        p.web.requestFocus()
    }

    /** A first close sends the page to its farewell, so unload handlers can send a last update. */
    private fun leave(p: Page) {
        if (p.leaving) {
            drop(p, farewell = false)
            return
        }
        drop(p, farewell = true)
    }

    private fun drop(p: Page, farewell: Boolean) {
        if (page === p) {
            page = null
            back.isEnabled = false
            cover()
        }
        val act = activity.get()
        if (p.host != null && act != null) immersive(act, false)
        // Quit from the overlay: the page leaves in view, over Vector.
        if (p.frame.alpha < 1f) {
            p.frame.alpha = 1f
            nativeOverlay(p.label, false)
        }
        if (p.parked) nativeParked(p.label, -1)
        p.parked = false
        p.pendingPermission?.deny()
        p.pendingPermission = null
        val root = p.frame.parent as? ViewGroup
        val gone = Runnable {
            root?.removeView(p.frame)
            if (page == null) root?.viewTreeObserver?.removeOnPreDrawListener(watch)
            p.web.destroy()
            nativeClosed(p.label)
        }
        act?.view?.requestFocus()
        if (farewell && !p.leaving) {
            p.leaving = true
            p.web.loadUrl(p.farewell)
            p.frame.animate().translationY((root?.height ?: 0).toFloat()).setDuration(200)
                .setInterpolator(AccelerateInterpolator())
                .withEndAction { main.postDelayed(gone, 120) }.start()
        } else {
            p.frame.animate().alpha(0f).setDuration(120).withEndAction(gone).start()
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun base(act: MainActivity): WebView = workers.let { WebView(act) }.apply {
        setBackgroundColor(Color.BLACK)
        settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
            setGeolocationEnabled(false)
            mediaPlaybackRequiresUserGesture = false
            @Suppress("DEPRECATION")
            setDatabaseEnabled(true)
            setSupportZoom(false)
            builtInZoomControls = false
            displayZoomControls = false
            setSupportMultipleWindows(false)
        }
    }

    private fun startScript(web: WebView, script: String, origin: String): Boolean {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) return false
        return try {
            WebViewCompat.addDocumentStartJavaScript(web, script, setOf(origin))
            true
        } catch (e: Exception) {
            Log.w(TAG, "document-start script refused", e)
            false
        }
    }

    private fun miniAppView(act: MainActivity, label: String, host: String, init: String): WebView {
        val web = base(act)
        val origin = "http://$host"
        web.addJavascriptInterface(object {
            @JavascriptInterface
            fun postMessage(body: String) = nativeIpc(label, body)
        }, "ipc")
        val early = startScript(web, init, origin)
        web.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
                val p = page?.takeIf { it.label == label } ?: return blocked()
                return intercept(p, request)
            }

            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val ok = request.url.scheme == "http" && request.url.host == host
                if (!ok) Log.w(TAG, "Mini App navigation blocked")
                return !ok
            }

            override fun onPageStarted(view: WebView, url: String?, favicon: android.graphics.Bitmap?) {
                if (!early) view.evaluateJavascript(init, null)
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                page?.takeIf { it.web === view }?.let { gone(it, io.vectorapp.Strings.t("android-miniapp-crashed", "The Mini App stopped unexpectedly")) }
                return true
            }

            override fun onReceivedSslError(view: WebView, handler: SslErrorHandler, error: SslError) = handler.cancel()
        }
        web.webChromeClient = object : Dialogs() {
            override fun onConsoleMessage(msg: ConsoleMessage): Boolean {
                if (msg.messageLevel() == ConsoleMessage.MessageLevel.ERROR) Log.w(TAG, "[MiniApp] ${msg.message()}")
                return true
            }

            override fun onPermissionRequest(request: PermissionRequest) = permit(label, request)

            override fun onShowCustomView(view: View, callback: CustomViewCallback) = custom(view, callback)

            override fun onHideCustomView() = uncustom()
        }
        return web
    }

    private fun playerView(act: MainActivity, origin: String, shim: String): WebView {
        val web = base(act)
        web.settings.domStorageEnabled = false
        web.addJavascriptInterface(object {
            @JavascriptInterface
            fun postMessage(body: String) = nativeIpc(PLAYER, body)
        }, "ipc")
        val early = startScript(web, shim, origin)
        web.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val url = request.url
                val same = "${url.scheme}://${url.authority}" == origin
                val frame = url.scheme == "https" && url.host in PLAYER_FRAMES
                if (same || (frame && !request.isForMainFrame)) return false
                if (url.scheme == "https" || url.scheme == "http") nativeBrowse(url.toString())
                return true
            }

            override fun onPageStarted(view: WebView, url: String?, favicon: android.graphics.Bitmap?) {
                if (!early) view.evaluateJavascript(shim, null)
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                page?.takeIf { it.web === view }?.let { gone(it, io.vectorapp.Strings.t("android-player-crashed", "The player stopped unexpectedly")) }
                return true
            }
        }
        web.webChromeClient = object : Dialogs() {
            override fun onShowCustomView(view: View, callback: CustomViewCallback) = custom(view, callback)
            override fun onHideCustomView() = uncustom()
        }
        return web
    }

    private var customCallback: WebChromeClient.CustomViewCallback? = null

    private fun custom(view: View, callback: WebChromeClient.CustomViewCallback) {
        val p = page ?: return callback.onCustomViewHidden()
        val act = activity.get() ?: return callback.onCustomViewHidden()
        p.custom = view
        customCallback = callback
        view.setBackgroundColor(Color.BLACK)
        p.frame.addView(view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        immersive(act, true)
    }

    private fun uncustom() {
        val p = page ?: return
        val view = p.custom ?: return
        p.custom = null
        p.frame.removeView(view)
        customCallback?.onCustomViewHidden()
        customCallback = null
        val act = activity.get() ?: return
        if (p.host == null) immersive(act, false)
    }

    private fun gone(p: Page, why: String) {
        if (page === p) {
            page = null
            back.isEnabled = false
        }
        activity.get()?.let { if (p.host != null) immersive(it, false) }
        (p.frame.parent as? ViewGroup)?.removeView(p.frame)
        p.web.destroy()
        nativeFailed(p.label, why)
    }

    private fun intercept(p: Page, request: WebResourceRequest): WebResourceResponse {
        val url = request.url
        if (url.scheme != "http" || url.host != p.host) return blocked()
        val headers = ArrayList<String>(request.requestHeaders.size * 2)
        for ((k, v) in request.requestHeaders) {
            headers.add(k)
            headers.add(v)
        }
        val served = Served()
        if (!nativeServe(p.label, request.method, url.toString(), headers.toTypedArray(), served)) {
            return plain(500, "Internal Server Error", "Internal error")
        }
        var mime = "application/octet-stream"
        var charset: String? = null
        val map = HashMap<String, String>()
        var i = 0
        while (i + 1 < served.headers.size) {
            val k = served.headers[i]
            val v = served.headers[i + 1]
            if (k.equals("content-type", ignoreCase = true)) {
                val parts = v.split(';')
                mime = parts[0].trim()
                charset = parts.drop(1).map { it.trim() }.firstOrNull { it.startsWith("charset=", true) }?.substringAfter('=')
            } else {
                map[k] = v
            }
            i += 2
        }
        return WebResourceResponse(mime, charset, served.status, served.reason, map, ByteArrayInputStream(served.body))
    }

    private fun blocked() = plain(403, "Forbidden", "Access denied")

    private fun plain(status: Int, reason: String, text: String) =
        WebResourceResponse("text/plain", "UTF-8", status, reason, mapOf("X-Content-Type-Options" to "nosniff"), ByteArrayInputStream(text.toByteArray()))

    /** Camera and microphone only where the user granted the app them in Vector, then Android. */
    private fun permit(label: String, request: PermissionRequest) {
        val act = activity.get()?.takeIf { !barred } ?: return request.deny()
        val vector = (nativeGranted(label) ?: "").split(',').map { it.trim() }.toSet()
        val grant = ArrayList<String>()
        val ask = ArrayList<String>()
        for (r in request.resources) {
            val (word, perm) = when (r) {
                PermissionRequest.RESOURCE_AUDIO_CAPTURE -> "microphone" to Manifest.permission.RECORD_AUDIO
                PermissionRequest.RESOURCE_VIDEO_CAPTURE -> "camera" to Manifest.permission.CAMERA
                else -> continue
            }
            if (word !in vector) continue
            grant.add(r)
            if (act.checkSelfPermission(perm) != PackageManager.PERMISSION_GRANTED) ask.add(perm)
        }
        if (grant.isEmpty()) return request.deny()
        if (ask.isEmpty()) return request.grant(grant.toTypedArray())
        page?.pendingPermission?.deny()
        page?.pendingPermission = request
        act.requestPermissions(ask.toTypedArray(), PERMISSIONS)
    }

    private fun immersive(act: MainActivity, on: Boolean) {
        val c = WindowCompat.getInsetsController(act.window, act.window.decorView)
        if (on) {
            c.hide(WindowInsetsCompat.Type.systemBars())
            c.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        } else {
            c.show(WindowInsetsCompat.Type.systemBars())
        }
    }

    @JvmStatic external fun nativeIpc(label: String, body: String)
    @JvmStatic external fun nativeClosed(label: String)
    @JvmStatic external fun nativeAnswer(label: String, yes: Boolean)
    @JvmStatic external fun nativeOverlay(label: String, open: Boolean)
    @JvmStatic external fun nativeParked(label: String, played: Long)
    @JvmStatic external fun nativeFailed(label: String, error: String)
    @JvmStatic external fun nativeBrowse(url: String)
    @JvmStatic external fun nativeGranted(label: String): String?
    @JvmStatic external fun nativeServe(label: String, method: String, url: String, headers: Array<String>, reply: Served): Boolean
}
