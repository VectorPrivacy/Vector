package io.vectorapp.ui

import android.Manifest
import android.annotation.SuppressLint
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.Outline
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.net.http.SslError
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewOutlineProvider
import android.view.ViewGroup
import android.view.animation.AccelerateInterpolator
import android.view.animation.DecelerateInterpolator
import android.webkit.ConsoleMessage
import android.webkit.JavascriptInterface
import android.webkit.PermissionRequest
import android.webkit.RenderProcessGoneDetail
import android.webkit.ServiceWorkerClient
import android.webkit.ServiceWorkerController
import android.webkit.SslErrorHandler
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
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
        /** The message notice showing over it. */
        var toast: View? = null
        /** The overlay is open over it: the page sleeps with its frame hidden. */
        var overlay = false
        /** Minimised: the page sleeps behind a pill that brings it back. */
        var pill: View? = null
        var pendingPermission: PermissionRequest? = null
    }

    private var page: Page? = null

    /** The SoundCloud widget, playing under the app's own player: attached, never seen. */
    private var headless: Pair<String, WebView>? = null
    /** A link card's video over GPUI's surface, where the window punches its hole. */
    private var inline: Pair<Passthrough, WebView>? = null
    private const val INLINE = "inline"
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
            val p = page ?: return
            val custom = p.custom
            if (custom != null) {
                p.web.webChromeClient?.onHideCustomView()
                return
            }
            // Back steps out of an app without ending it; the chip's ✕ closes it.
            if (p.host != null) minimise(p) else leave(p)
        }
    }

    fun attach(activity: MainActivity) {
        this.activity = WeakReference(activity)
        activity.onBackPressedDispatcher.addCallback(activity, back)
        // A Mini App's service worker fetches past the page's client: held to the same rules.
        try {
            ServiceWorkerController.getInstance().setServiceWorkerClient(object : ServiceWorkerClient() {
                override fun shouldInterceptRequest(request: WebResourceRequest): WebResourceResponse? {
                    val p = page ?: return blocked()
                    if (p.host == null) return null
                    return intercept(p, request)
                }
            })
        } catch (e: android.util.AndroidRuntimeException) {
            Log.w("vector", "No WebView: ${e.message}")
        }
    }

    fun paused(paused: Boolean) { main.post {
        inline?.second?.let {
            if (paused) {
                it.evaluateJavascript(PAUSE_INLINE, null)
                it.onPause()
            } else {
                it.onResume()
            }
        }
        val web = page?.web ?: return@post
        if (paused) web.onPause() else if (page?.pill == null) web.onResume()
    } }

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
            frame.addView(chip(act) { openOverlay(p) })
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

    private fun mount(act: MainActivity, p: Page, slide: Boolean) {
        val root = act.findViewById<ViewGroup>(android.R.id.content)
        root.addView(p.frame, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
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

    /** The chip opens Vector's overlay in GPUI's window; the page sleeps behind it until it closes. */
    private fun openOverlay(p: Page) {
        val act = activity.get() ?: return
        if (p.pill != null || p.overlay) return
        p.overlay = true
        dismissToast(p)
        snapshot(act, p)
        back.isEnabled = false
        immersive(act, false)
        p.web.onPause()
        p.frame.visibility = View.GONE
        act.view?.requestFocus()
        nativeOverlay(p.label, true)
    }

    /** What the page shows now, for the overlay's screenshot: it sleeps behind the overlay. */
    private fun snapshot(act: MainActivity, p: Page) {
        val file = java.io.File(act.cacheDir, "overlay-shot.png")
        file.delete()
        try {
            val w = p.web
            if (w.width <= 0 || w.height <= 0) return
            val bitmap = android.graphics.Bitmap.createBitmap(w.width, w.height, android.graphics.Bitmap.Config.ARGB_8888)
            w.draw(android.graphics.Canvas(bitmap))
            file.outputStream().use { bitmap.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, it) }
            bitmap.recycle()
        } catch (e: Exception) {
            Log.w(TAG, "overlay snapshot failed", e)
            file.delete()
        }
    }

    /** A message notice in Vector's style over the page; a tap opens the overlay on its chat. */
    @JvmStatic fun toast(label: String, title: String, body: String) { post {
        val act = activity.get() ?: return@post
        val p = page?.takeIf { it.label == label && !it.overlay && it.pill == null && it.host != null } ?: return@post
        p.toast?.let { (it.parent as? ViewGroup)?.removeView(it) }
        val view = toastCard(act, title, body) { dismissToast(p); openOverlay(p) }
        p.toast = view
        p.frame.addView(view)
        view.translationY = -view.height.toFloat() - 40f
        view.alpha = 0f
        view.animate().translationY(0f).alpha(1f).setDuration(220).setInterpolator(DecelerateInterpolator()).start()
        view.postDelayed({ if (p.toast === view) dismissToast(p) }, 6000)
    } }

    private fun dismissToast(p: Page) {
        val view = p.toast ?: return
        p.toast = null
        view.animate().alpha(0f).translationY(-24f).setDuration(160).withEndAction { (view.parent as? ViewGroup)?.removeView(view) }.start()
    }

    @SuppressLint("SetTextI18n")
    private fun toastCard(act: MainActivity, title: String, body: String, onTap: () -> Unit): View {
        val d = act.resources.displayMetrics.density
        fun pad(v: Float) = (v * d).roundToInt()
        val column = android.widget.LinearLayout(act).apply {
            orientation = android.widget.LinearLayout.VERTICAL
            setPadding(pad(14f), pad(10f), pad(14f), pad(10f))
            background = GradientDrawable().apply {
                cornerRadius = 16 * d
                setColor(0xF2101214.toInt())
                setStroke((1.5f * d).roundToInt(), 0x26FFFFFF)
            }
            elevation = 10 * d
            addView(TextView(act).apply {
                text = title
                textSize = 14f
                typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
                setTextColor(Color.WHITE)
                maxLines = 1
                ellipsize = android.text.TextUtils.TruncateAt.END
            })
            addView(TextView(act).apply {
                text = body
                textSize = 13f
                setTextColor(0xFFCFCFCF.toInt())
                maxLines = 2
                ellipsize = android.text.TextUtils.TruncateAt.END
            })
            addView(TextView(act).apply {
                text = io.vectorapp.Strings.t("android-miniapp-reply", "Tap to reply")
                textSize = 11f
                setTextColor(0xFF59D68C.toInt())
                setPadding(0, pad(4f), 0, 0)
            })
            setOnClickListener { onTap() }
        }
        // Clear of the status bar and the chip's corner.
        column.layoutParams = FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP).apply {
            setMargins(pad(12f), pad(12f), pad(68f), 0)
        }
        return column
    }

    @JvmStatic fun overlayClosed(label: String) { post {
        val p = page?.takeIf { it.label == label && it.overlay } ?: return@post
        p.overlay = false
        restore(p)
    } }

    private fun show(p: Page) {
        if (p.pill != null) return restore(p)
        p.frame.bringToFront()
        p.web.requestFocus()
    }

    /** The app steps aside, paused, so its chat can be used: a pill brings it back. */
    private fun minimise(p: Page) {
        val act = activity.get() ?: return
        if (p.pill != null) return
        val root = p.frame.parent as? ViewGroup ?: return
        back.isEnabled = false
        immersive(act, false)
        p.web.onPause()
        p.frame.animate().translationY(root.height.toFloat()).setDuration(220)
            .setInterpolator(AccelerateInterpolator())
            .withEndAction { p.frame.visibility = View.GONE }.start()
        val resume = pill(act, p.frame.contentDescription?.toString() ?: "") { restore(p) }
        root.addView(resume)
        p.pill = resume
        act.view?.requestFocus()
    }

    private fun restore(p: Page) {
        val act = activity.get() ?: return
        p.pill?.let { (it.parent as? ViewGroup)?.removeView(it) }
        p.pill = null
        p.frame.visibility = View.VISIBLE
        p.frame.bringToFront()
        p.frame.animate().translationY(0f).setDuration(260).setInterpolator(DecelerateInterpolator())
            .setUpdateListener { uncover(p.frame) }.start()
        p.web.onResume()
        immersive(act, true)
        back.isEnabled = true
        p.web.requestFocus()
    }

    /** A minimised app: its name on a pill above the composer; a tap reopens it. */
    @SuppressLint("SetTextI18n")
    private fun pill(act: MainActivity, title: String, onTap: () -> Unit): View {
        val d = act.resources.displayMetrics.density
        return TextView(act).apply {
            text = "🎮  $title"
            textSize = 14f
            maxLines = 1
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            setPadding((16 * d).roundToInt(), (10 * d).roundToInt(), (16 * d).roundToInt(), (10 * d).roundToInt())
            contentDescription = io.vectorapp.Strings.t("android-miniapp-resume", "Back to the Mini App")
            background = GradientDrawable().apply {
                cornerRadius = 22 * d
                setColor(0xEE0E0E10.toInt())
                setStroke((1.5f * d).roundToInt(), 0x6659D68C)
            }
            elevation = 8 * d
            layoutParams = FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply {
                topMargin = (56 * d).roundToInt()
            }
            setOnClickListener { onTap() }
        }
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
        }
        val act = activity.get()
        if (p.host != null && act != null) immersive(act, false)
        p.pill?.let { (it.parent as? ViewGroup)?.removeView(it) }
        p.pill = null
        p.pendingPermission?.deny()
        p.pendingPermission = null
        val root = p.frame.parent as? ViewGroup
        val gone = Runnable {
            root?.removeView(p.frame)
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
    private fun base(act: MainActivity): WebView = WebView(act).apply {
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
        web.webChromeClient = object : WebChromeClient() {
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
        web.webChromeClient = object : WebChromeClient() {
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
        val act = activity.get() ?: return request.deny()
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

    /** Vector's way in: a small round chip that dims at rest, drags to any edge, and opens the overlay on tap. */
    @SuppressLint("ClickableViewAccessibility", "SetTextI18n")
    private fun chip(act: MainActivity, onTap: () -> Unit): View {
        val d = act.resources.displayMetrics.density
        val size = (44 * d).roundToInt()
        val margin = 12 * d
        val chip = TextView(act).apply {
            text = "V"
            typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
            textSize = 18f
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            contentDescription = io.vectorapp.Strings.t("android-miniapp-overlay", "Open the overlay")
            background = GradientDrawable().apply {
                shape = GradientDrawable.OVAL
                setColor(0xCC0E0E10.toInt())
                setStroke((1.5f * d).roundToInt(), 0x40FFFFFF)
            }
            elevation = 6 * d
            alpha = 0.55f
        }
        val lp = FrameLayout.LayoutParams(size, size, Gravity.TOP or Gravity.START)
        chip.layoutParams = lp
        val dim = Runnable { chip.animate().alpha(0.55f).setDuration(250).start() }
        fun wake() {
            chip.animate().cancel()
            chip.alpha = 1f
            chip.removeCallbacks(dim)
            chip.postDelayed(dim, 2500)
        }
        chip.addOnLayoutChangeListener(object : View.OnLayoutChangeListener {
            override fun onLayoutChange(v: View, l: Int, t: Int, r: Int, b: Int, ol: Int, ot: Int, or: Int, ob: Int) {
                val parent = v.parent as? View ?: return
                if (parent.width == 0) return
                v.removeOnLayoutChangeListener(this)
                val cut = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) v.rootWindowInsets?.displayCutout?.safeInsetTop ?: 0 else 0
                v.x = parent.width - size - margin
                v.y = cut + margin + 2 * d
            }
        })
        var downX = 0f
        var downY = 0f
        var startX = 0f
        var startY = 0f
        var dragging = false
        val slop = 6 * d
        chip.setOnTouchListener { v, e ->
            val parent = v.parent as View
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    downX = e.rawX; downY = e.rawY; startX = v.x; startY = v.y; dragging = false
                    v.animate().cancel()
                    wake()
                    v.scaleX = 0.92f; v.scaleY = 0.92f
                }
                MotionEvent.ACTION_MOVE -> {
                    val dx = e.rawX - downX
                    val dy = e.rawY - downY
                    if (!dragging && dx * dx + dy * dy > slop * slop) dragging = true
                    if (dragging) {
                        v.x = (startX + dx).coerceIn(margin, parent.width - size - margin)
                        v.y = (startY + dy).coerceIn(margin, parent.height - size - margin)
                        wake()
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    v.scaleX = 1f; v.scaleY = 1f
                    if (dragging) {
                        val left = v.x
                        val right = parent.width - v.x - size
                        val top = v.y
                        val bottom = parent.height - v.y - size
                        val m = minOf(left, right, top, bottom)
                        var tx = v.x
                        var ty = v.y
                        when {
                            abs(m - left) < 0.5f -> tx = margin
                            abs(m - right) < 0.5f -> tx = parent.width - size - margin
                            abs(m - top) < 0.5f -> ty = margin
                            else -> ty = parent.height - size - margin
                        }
                        v.animate().x(tx).y(ty).setDuration(240).setInterpolator(DecelerateInterpolator()).start()
                    } else if (e.actionMasked == MotionEvent.ACTION_UP) {
                        onTap()
                    }
                    dragging = false
                }
            }
            true
        }
        return chip
    }

    @JvmStatic external fun nativeIpc(label: String, body: String)
    @JvmStatic external fun nativeClosed(label: String)
    @JvmStatic external fun nativeOverlay(label: String, open: Boolean)
    @JvmStatic external fun nativeFailed(label: String, error: String)
    @JvmStatic external fun nativeBrowse(url: String)
    @JvmStatic external fun nativeGranted(label: String): String?
    @JvmStatic external fun nativeServe(label: String, method: String, url: String, headers: Array<String>, reply: Served): Boolean
}
