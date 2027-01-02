package io.vectorapp.ui

import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Shader
import android.graphics.Typeface
import android.os.Build
import android.os.Bundle
import android.text.TextPaint
import android.text.TextUtils
import android.view.Choreographer
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.core.graphics.PathParser
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Vector's way in over a Mini App: a tab gripping the screen's edge. Pulled, it comes away as a
 * ball; let go, it stretches out and grips the nearest edge. A message slides out of it as a peek,
 * and a tap opens the overlay. It covers the page to draw anywhere on it, and leaves every touch
 * outside its own shape to the page.
 *
 * Lengths are in dp. At rest it is one small bitmap and asks for no frames.
 */
@SuppressLint("ViewConstructor")
internal class EdgeTab(context: Context, private val onOpen: () -> Unit) : View(context) {
    enum class Edge { RIGHT, LEFT, TOP, BOTTOM }

    private class Spring(var x: Float, stiffness: Float, damping: Float) {
        var to = x
        var v = 0f
        private var k = 0f
        private var c = 0f

        init { tune(stiffness, damping) }

        fun tune(stiffness: Float, damping: Float) {
            k = stiffness
            c = 2 * damping * sqrt(stiffness)
        }

        fun step(dt: Float) {
            v += (k * (to - x) - c * v) * dt
            x += v * dt
        }

        fun snap() {
            x = to
            v = 0f
        }

        fun still(e: Float) = abs(to - x) < e && abs(v) < e * 20
    }

    private class Peek(val title: String, val body: String, val face: Bitmap?)

    private val density = resources.displayMetrics.density
    private val prefs = context.getSharedPreferences("edge_tab", Context.MODE_PRIVATE)

    /** Which edge it grips, and how far along it. */
    private var edge = Edge.entries.getOrElse(prefs.getInt("edge", 0)) { Edge.RIGHT }
    private var along = prefs.getFloat("along", 0f)

    private val ballX = Spring(0f, 420f, .78f)
    private val ballY = Spring(0f, 420f, .78f)
    /** 0 a loose ball, 1 gripping the edge. */
    private val grip = Spring(1f, 380f, .55f)
    /** How far the peek has slid out. */
    private val reachOut = Spring(0f, 260f, .74f)
    private val glow = Spring(IDLE_ALPHA, 200f, 1f)
    /** The mark's colour: 0 grey, 1 Vector's green while something is unread. */
    private val lit = Spring(0f, 120f, 1f)
    private val springs = arrayOf(ballX, ballY, grip, reachOut, glow, lit)

    private var awake = false
    private var peek: Peek? = null
    private var peeking = false

    private var dragging = false
    /** The edge a dragged ball's neck holds, and when it took hold. */
    private var cling = edge
    private var clungAt = 0L

    private var cutouts: List<RectF> = emptyList()
    private val safe = RectF()

    private val choreographer = Choreographer.getInstance()
    private var running = false
    private var lastFrame = 0L
    private var still: Bitmap? = null
    private val stillAt = Rect()

    private val w get() = width / density
    private val h get() = height / density

    init {
        contentDescription = io.vectorapp.Strings.t("android-miniapp-overlay", "Open the overlay")
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_YES
        isFocusable = false
        isHapticFeedbackEnabled = true
    }

    // ---- What the host tells it

    /** A message landed: it slides out of the tab, then tucks back in. */
    fun message(title: String, body: String, face: Bitmap?) {
        if (dragging) return
        peek = Peek(fit(title, NAME, w), fit(body, WORDS, w), face)
        peeking = true
        val p = peek ?: return
        val long = PEEK_TEXT + max(NAME.measureText(p.title), WORDS.measureText(p.body)) + 18
        reachOut.to = max(0f, long - if (upright(edge)) AWAKE + R else 2 * R)
        removeCallbacks(tuck)
        postDelayed(tuck, PEEK_MS)
        stir()
        @Suppress("DEPRECATION")
        announceForAccessibility("$title: $body")
    }

    /** A voice party's microphone: 0 none, 1 live, 2 muted. */
    private var mic = 0

    fun mic(state: Int) {
        if (mic == state) return
        mic = state
        still = null
        invalidate()
        run()
    }

    /** Whether anything is unread in Vector. */
    fun unread(any: Boolean) {
        val to = if (any) 1f else 0f
        if (lit.to == to) return
        lit.to = to
        run()
    }

    /** The overlay opened: the peek has done its work. */
    fun seen() {
        removeCallbacks(tuck)
        tuckNow()
    }

    private fun fit(text: String, paint: TextPaint, room: Float) =
        TextUtils.ellipsize(text.replace('\n', ' '), paint, max(40f, min(PEEK_MAX, room - 40) - PEEK_TEXT - 18), TextUtils.TruncateAt.END).toString()

    private val tuck = Runnable { tuckNow() }

    private fun tuckNow() {
        peeking = false
        reachOut.to = 0f
        stir()
    }

    private val rest = Runnable {
        if (dragging || peeking) return@Runnable
        awake = false
        glow.to = IDLE_ALPHA
        aim()
        run()
    }

    private fun stir() {
        awake = true
        glow.to = 1f
        removeCallbacks(rest)
        postDelayed(rest, IDLE_MS)
        aim()
        run()
    }

    // ---- Where it lives

    private fun upright(e: Edge) = e == Edge.LEFT || e == Edge.RIGHT

    /** How far `x`, `y` is from edge `e`. */
    private fun depth(e: Edge, x: Float, y: Float) = when (e) {
        Edge.LEFT -> x
        Edge.RIGHT -> w - x
        Edge.TOP -> y
        Edge.BOTTOM -> h - y
    }

    private fun nearest(x: Float, y: Float) = Edge.entries.minBy { depth(it, x, y) }

    /** The stretch of `e` the tab's middle may rest on. */
    private fun span(e: Edge): ClosedFloatingPointRange<Float> {
        val m = R + FLARE + 4
        val from = m + if (upright(e)) safe.top else safe.left
        val to = (if (upright(e)) h - safe.bottom else w - safe.right) - m
        return from..max(from, to)
    }

    /** Aims the springs at the spot it rests on, clear of the camera's cutout. */
    private fun aim() {
        if (dragging || width == 0) return
        val s = span(edge)
        var at = s.start + along.coerceIn(0f, 1f) * (s.endInclusive - s.start)
        val half = R + FLARE + if (upright(edge)) 0f else reachOut.to / 2
        if (!upright(edge)) at = at.coerceIn(half, max(half, w - half))
        for (r in cutouts) {
            val gap = when (edge) {
                Edge.LEFT -> r.left
                Edge.RIGHT -> w - r.right
                Edge.TOP -> r.top
                Edge.BOTTOM -> h - r.bottom
            }
            if (gap > AWAKE + R) continue
            val (from, to) = if (upright(edge)) r.top to r.bottom else r.left to r.right
            if (at + half <= from || at - half >= to) continue
            val end = if (upright(edge)) h else w
            val before = from - half
            val after = to + half
            at = if (before >= half && (at < (from + to) / 2 || after > end - half)) before else after
        }
        val d = if (awake) AWAKE else TUCKED
        ballX.to = when (edge) { Edge.LEFT -> d; Edge.RIGHT -> w - d; else -> at }
        ballY.to = when (edge) { Edge.TOP -> d; Edge.BOTTOM -> h - d; else -> at }
    }

    private fun measureInsets() {
        val cut = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) rootWindowInsets?.displayCutout else null
        if (cut == null || Build.VERSION.SDK_INT < Build.VERSION_CODES.P) {
            cutouts = emptyList()
            safe.setEmpty()
            return
        }
        // Insets are the window's; the page may start below or beside them.
        val at = IntArray(2)
        getLocationInWindow(at)
        val (x, y) = at
        val right = rootView.width - x - width
        val bottom = rootView.height - y - height
        fun left(inset: Int, taken: Int) = max(0, inset - taken) / density
        safe.set(left(cut.safeInsetLeft, x), left(cut.safeInsetTop, y), left(cut.safeInsetRight, right), left(cut.safeInsetBottom, bottom))
        cutouts = cut.boundingRects.map { RectF((it.left - x) / density, (it.top - y) / density, (it.right - x) / density, (it.bottom - y) / density) }
            .filter { it.right > 0 && it.bottom > 0 && it.left < w && it.top < h }
    }

    /** Its own box, with the peek. */
    private fun box(e: Edge): RectF {
        val (x, y) = ballX.x to ballY.x
        val d = depth(e, x, y)
        val long = if (upright(e)) d + reachOut.x + R else 2 * R + reachOut.x
        return when (e) {
            Edge.LEFT -> RectF(0f, y - R, long, y + R)
            Edge.RIGHT -> RectF(w - long, y - R, w, y + R)
            Edge.TOP -> RectF(x - long / 2, 0f, x + long / 2, d + R)
            Edge.BOTTOM -> RectF(x - long / 2, h - d - R, x + long / 2, h)
        }
    }

    // ---- Its frames, asked for only while something moves

    private val tick = Choreographer.FrameCallback { now ->
        val dt = if (lastFrame == 0L) 1 / 60f else min(.05f, (now - lastFrame) / 1e9f)
        lastFrame = now
        step(dt, now)
    }

    private fun run() {
        if (!isAttachedToWindow || !isShown || !ValueAnimator.areAnimatorsEnabled()) {
            if (!dragging) return settle()
            springs.forEach { it.snap() }
            return repaint()
        }
        if (running) return
        running = true
        lastFrame = 0L
        choreographer.postFrameCallback(tick)
    }

    private fun step(dt: Float, now: Long) {
        // It grips once it is close enough to touch, so the stretch happens at the edge.
        if (!dragging && grip.to == 0f && depth(edge, ballX.x, ballY.x) - R < 14) {
            grip.to = 1f
            performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
        }
        if (dragging && depth(cling, ballX.x, ballY.x) - R > REACH) {
            val to = nearest(ballX.x, ballY.x)
            if (to != cling) {
                cling = to
                clungAt = now
            }
        }
        val n = max(1, ceil(dt * 240).toInt())
        repeat(n) { springs.forEach { it.step(dt / n) } }
        val rests = !dragging && grip.to == 1f && ballX.still(.1f) && ballY.still(.1f) && reachOut.still(.1f) && grip.still(.004f) && glow.still(.004f) && lit.still(.004f)
        if (rests) return settle()
        repaint()
        choreographer.postFrameCallback(tick)
    }

    private fun repaint() {
        still = null
        invalidate()
    }

    /** Straight to where it was going, as one picture that costs the page nothing to sit under. */
    private fun settle() {
        choreographer.removeFrameCallback(tick)
        running = false
        grip.to = 1f
        springs.forEach { it.snap() }
        if (!peeking) peek = null
        still = null
        if (width > 0 && height > 0) {
            val b = box(edge)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                systemGestureExclusionRects = listOf(Rect((b.left * density).toInt(), (b.top * density).toInt(), (b.right * density).toInt(), (b.bottom * density).toInt()))
            }
            // Room for the shoulders and the soft rim.
            b.inset(-FLARE - 5, -FLARE - 5)
            stillAt.set((b.left * density).toInt(), (b.top * density).toInt(), (b.right * density).roundToInt(), (b.bottom * density).roundToInt())
            if (!stillAt.intersect(0, 0, width, height)) stillAt.set(0, 0, 1, 1)
            still = Bitmap.createBitmap(stillAt.width(), stillAt.height(), Bitmap.Config.ARGB_8888).also {
                val c = Canvas(it)
                c.translate(-stillAt.left.toFloat(), -stillAt.top.toFloat())
                paint(c)
            }
        }
        invalidate()
    }

    override fun onSizeChanged(nw: Int, nh: Int, ow: Int, oh: Int) {
        measureInsets()
        lift(null)
        aim()
        settle()
        // The first look is wide awake, so a player sees where it is.
        if (ow == 0) stir()
    }

    override fun onApplyWindowInsets(insets: android.view.WindowInsets): android.view.WindowInsets {
        post {
            if (width == 0 || dragging) return@post
            val was = RectF(safe) to cutouts
            measureInsets()
            if (was != (safe to cutouts)) {
                aim()
                run()
            }
        }
        return super.onApplyWindowInsets(insets)
    }

    override fun onVisibilityAggregated(visible: Boolean) {
        super.onVisibilityAggregated(visible)
        if (visible) {
            stir()
        } else {
            lift(null)
            removeCallbacks(rest)
            awake = false
            glow.to = IDLE_ALPHA
            aim()
            settle()
        }
    }

    override fun onDetachedFromWindow() {
        super.onDetachedFromWindow()
        choreographer.removeFrameCallback(tick)
        running = false
        removeCallbacks(rest)
        removeCallbacks(tuck)
    }

    // ---- Its look

    override fun onDraw(canvas: Canvas) {
        val b = still
        if (b != null) canvas.drawBitmap(b, stillAt.left.toFloat(), stillAt.top.toFloat(), null) else paint(canvas)
    }

    private val shape = Path()
    private val turn = Matrix()
    private val arc = RectF()

    /** Along edge `e`: u away from it, v along it. */
    private fun frame(e: Edge, x: Float, y: Float) {
        turn.setValues(
            when (e) {
                Edge.LEFT -> floatArrayOf(1f, 0f, 0f, 0f, 1f, y, 0f, 0f, 1f)
                Edge.RIGHT -> floatArrayOf(-1f, 0f, w, 0f, 1f, y, 0f, 0f, 1f)
                Edge.TOP -> floatArrayOf(0f, 1f, x, 1f, 0f, 0f, 0f, 0f, 1f)
                Edge.BOTTOM -> floatArrayOf(0f, 1f, x, -1f, 0f, h, 0f, 0f, 1f)
            },
        )
    }

    /** The ball at depth `d`, its neck to the edge a thread as it first touches (`near`) and square shoulders once it holds (`held`). */
    private fun outline(e: Edge, d: Float, held: Float, near: Float) {
        val p = shape
        p.reset()
        if (max(held, near) <= .01f) {
            p.addCircle(d, 0f, R, Path.Direction.CW)
            return
        }
        val out = if (upright(e)) reachOut.x else 0f
        val wide = if (upright(e)) 0f else max(0f, reachOut.x / 2)
        val half = (PI / 2).toFloat()
        val a = min(half, mix(.3f + .95f * near, half, held))
        val deg = Math.toDegrees(a.toDouble()).toFloat()
        // Tucked in, it has no shoulders to square.
        val foot = mix(R * near * 1.05f, R + FLARE * ((d - TUCKED) / (AWAKE - TUCKED)).coerceIn(0f, 1f), held)
        val ux = d - R * cos(a)
        val vy = R * sin(a)
        val pull = mix(6 + 10 * near, max(3f, ux * .5f + 4), held)
        val cu = mix(max(0f, ux) * .55f, 0f, held)
        val cv = mix(foot * .4f, R, held)
        fun turn(u: Float, v: Float, from: Float, sweep: Float) {
            arc.set(u - R, v - R, u + R, v + R)
            p.arcTo(arc, from, sweep, false)
        }
        p.moveTo(0f, -wide - foot)
        p.cubicTo(cu, -wide - cv, ux - sin(a) * pull, -wide - vy + cos(a) * pull, ux, -wide - vy)
        turn(d, -wide, 180 + deg, 90 - deg)
        turn(d + out, -wide, 270f, 90f)
        turn(d + out, wide, 0f, 90f)
        turn(d, wide, 90f, 90 - deg)
        p.cubicTo(ux - sin(a) * pull, wide + vy - cos(a) * pull, cu, wide + cv, 0f, wide + foot)
    }

    private fun paint(canvas: Canvas) {
        canvas.save()
        canvas.scale(density, density)
        val x = ballX.x
        val y = ballY.x
        val e = if (dragging) cling else edge
        val d = depth(e, x, y)
        val gap = d - R
        val fresh = if (dragging) ((lastFrame - clungAt) / 160e6f).coerceIn(0f, 1f) else 1f
        val near = (1 - gap / REACH).coerceIn(0f, 1f) * fresh
        val held = grip.x.coerceIn(0f, 1.15f) * (1 - (gap - 10) / 26).coerceIn(0f, 1f)
        val alpha = glow.x.coerceIn(0f, 1f)

        canvas.save()
        // A loose ball stretches the way it flies.
        val stretch = (1 - 8 * max(near, held)).coerceAtLeast(0f) * min(.2f, hypot(ballX.v, ballY.v) / 5000)
        if (stretch > .005f) {
            val way = Math.toDegrees(atan2(ballY.v, ballX.v).toDouble()).toFloat()
            canvas.rotate(way, x, y)
            canvas.scale(1 + stretch, 1 - stretch * .7f, x, y)
            canvas.rotate(-way, x, y)
        }
        frame(e, x, y)
        canvas.concat(turn)
        outline(e, d, held, near)
        // Rims in place of a blurred shadow, which a moving path would blur again each frame.
        for (thick in SHADE) line(canvas, 0x000000, .06f * alpha, thick)
        FILL.color = ink(0x111114, .9f * alpha)
        canvas.drawPath(shape, FILL)
        line(canvas, 0xFFFFFF, .24f * alpha, 1.3f)
        canvas.restore()

        val said = peek
        val talk = if (said == null) 0f else (reachOut.x / 60).coerceIn(0f, 1f)
        val up = ((d - TUCKED) / (AWAKE - TUCKED)).coerceIn(0f, 1f)
        if (talk < 1) mark(canvas, e, x, y, d, held, up, alpha * (1 - talk), 1 - talk)
        if (said != null && talk > 0) words(canvas, said, box(e), talk, alpha * talk)
        // Never faded: a live microphone must show however far the tab has tucked away.
        if (mic != 0 && talk < 1) {
            val off = R * .6f
            val mx = if (e == Edge.RIGHT) x - off else x + off
            val my = if (e == Edge.TOP) y + off else y - off
            FILL.color = ink(if (mic == 1) 0xFF5C5C else 0x8A8A8E, 1f)
            canvas.drawCircle(mx, my, 5f, FILL)
        }
        canvas.restore()
    }

    private fun line(canvas: Canvas, rgb: Int, a: Float, thick: Float) {
        LINE.color = ink(rgb, a)
        LINE.strokeWidth = thick
        canvas.drawPath(shape, LINE)
    }

    private fun mark(canvas: Canvas, e: Edge, x: Float, y: Float, d: Float, held: Float, up: Float, alpha: Float, bright: Float) {
        val off = max(d - 2 * held.coerceIn(0f, 1f), 11f) - d
        val mx = x + when (e) { Edge.LEFT -> off; Edge.RIGHT -> -off; else -> 0f }
        val my = y + when (e) { Edge.TOP -> off; Edge.BOTTOM -> -off; else -> 0f }
        val s = mix(14f, 24f, up) / MARK_H
        canvas.save()
        canvas.translate(mx, my)
        canvas.scale(s, s)
        canvas.translate(-MARK_X, -MARK_Y)
        val green = lit.x.coerceIn(0f, 1f)
        if (green < 1) chevrons(canvas, GREY, alpha * (1 - green))
        // News keeps its full colour on a dimmed tab.
        if (green > 0) chevrons(canvas, GREEN, green * max(alpha, bright))
        canvas.restore()
    }

    private fun chevrons(canvas: Canvas, paint: Paint, alpha: Float) {
        for ((path, opacity) in MARK) {
            paint.alpha = (255 * opacity * alpha).roundToInt()
            canvas.drawPath(path, paint)
        }
    }

    private fun words(canvas: Canvas, p: Peek, b: RectF, talk: Float, alpha: Float) {
        val my = b.bottom - R
        val fx = b.left + R + 2
        val r = 16 * mix(.5f, 1f, talk)
        canvas.save()
        canvas.clipRect(b.left, b.top, b.right - 8, b.bottom)
        if (p.face != null) {
            val side = min(p.face.width, p.face.height).toFloat()
            FACE.shader = BitmapShader(p.face, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP).apply {
                setLocalMatrix(Matrix().apply {
                    setTranslate(-p.face.width / 2f, -p.face.height / 2f)
                    postScale(2 * r / side, 2 * r / side)
                    postTranslate(fx, my)
                })
            }
            FACE.alpha = (255 * alpha).roundToInt()
            canvas.drawCircle(fx, my, r, FACE)
            FACE.shader = null
        } else {
            FILL.color = ink(0x3A3A40, alpha)
            canvas.drawCircle(fx, my, r, FILL)
            val first = p.title.trim().let { if (it.isEmpty()) "" else it.substring(0, it.offsetByCodePoints(0, 1)).uppercase() }
            INITIAL.color = ink(0xFFFFFF, alpha)
            canvas.drawText(first, fx, my + 5.3f, INITIAL)
        }
        NAME.color = ink(0xFFFFFF, alpha)
        WORDS.color = ink(0xD2D2D6, alpha)
        canvas.drawText(p.title, b.left + PEEK_TEXT, my - 3.6f, NAME)
        canvas.drawText(p.body, b.left + PEEK_TEXT, my + 13f, WORDS)
        canvas.restore()
    }

    // ---- Touch

    private var pointer = -1
    private var downX = 0f
    private var downY = 0f
    private var speed: VelocityTracker? = null
    private var movedAt = 0L

    private fun hit(x: Float, y: Float): Boolean {
        val b = box(edge)
        if (upright(edge)) b.inset(-14f, -4f) else b.inset(-4f, -14f)
        return b.contains(x, y)
    }

    override fun onTouchEvent(e: MotionEvent): Boolean {
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                val x = e.x / density
                val y = e.y / density
                if (!hit(x, y)) return false
                pointer = e.getPointerId(0)
                downX = x
                downY = y
                speed = VelocityTracker.obtain().apply { addMovement(e) }
                stir()
            }
            MotionEvent.ACTION_MOVE -> {
                val i = e.findPointerIndex(pointer)
                if (i < 0) return true
                speed?.addMovement(e)
                movedAt = e.eventTime
                val x = e.getX(i) / density
                val y = e.getY(i) / density
                if (!dragging && hypot(x - downX, y - downY) > 6) {
                    dragging = true
                    cling = edge
                    clungAt = 0L
                    peeking = false
                    removeCallbacks(tuck)
                    reachOut.to = 0f
                    grip.to = 0f
                    grip.tune(520f, .9f)
                    ballX.tune(1100f, .82f)
                    ballY.tune(1100f, .82f)
                }
                if (dragging) {
                    ballX.to = x.coerceIn(R, max(R, w - R))
                    ballY.to = y.coerceIn(R, max(R, h - R))
                    run()
                }
            }
            // Held still before it was let go, it is dropped, not thrown.
            MotionEvent.ACTION_UP -> if (dragging) lift(speed?.takeIf { e.eventTime - movedAt < 80 }) else if (pointer >= 0) {
                lift(null)
                performClick()
            }
            MotionEvent.ACTION_POINTER_UP -> if (e.getPointerId(e.actionIndex) == pointer) lift(speed?.takeIf { e.eventTime - movedAt < 80 })
            MotionEvent.ACTION_CANCEL -> lift(null)
        }
        return true
    }

    /** Lets go: a flick, read from `thrown`, carries on to the edge it was heading for. */
    private fun lift(thrown: VelocityTracker?) {
        if (dragging) {
            dragging = false
            thrown?.computeCurrentVelocity(1000)
            val vx = (thrown?.getXVelocity(pointer) ?: 0f) / density
            val vy = (thrown?.getYVelocity(pointer) ?: 0f) / density
            val x = ballX.to + vx * .16f
            val y = ballY.to + vy * .16f
            edge = nearest(x, y)
            if (hypot(vx, vy) > 600) {
                val tx = if (vx > 0) (w - ballX.to) / vx else if (vx < 0) -ballX.to / vx else Float.MAX_VALUE
                val ty = if (vy > 0) (h - ballY.to) / vy else if (vy < 0) -ballY.to / vy else Float.MAX_VALUE
                edge = if (tx < ty) (if (vx > 0) Edge.RIGHT else Edge.LEFT) else if (vy > 0) Edge.BOTTOM else Edge.TOP
            }
            val s = span(edge)
            along = (((if (upright(edge)) y else x) - s.start) / max(1f, s.endInclusive - s.start)).coerceIn(0f, 1f)
            prefs.edit().putInt("edge", edge.ordinal).putFloat("along", along).apply()
            ballX.tune(300f, .8f)
            ballY.tune(300f, .8f)
            grip.tune(380f, .5f)
            stir()
        }
        pointer = -1
        speed?.recycle()
        speed = null
    }

    override fun performClick(): Boolean {
        super.performClick()
        onOpen()
        return true
    }

    // ---- Screen readers: a button where the tab is, not a sheet over the page

    override fun onHoverEvent(event: MotionEvent) =
        if (event.actionMasked != MotionEvent.ACTION_HOVER_EXIT && !hit(event.x / density, event.y / density)) false else super.onHoverEvent(event)

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = "android.widget.Button"
        info.isClickable = true
        info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_CLICK)
        val at = IntArray(2)
        getLocationOnScreen(at)
        val b = box(edge)
        info.setBoundsInScreen(Rect(at[0] + (b.left * density).toInt(), at[1] + (b.top * density).toInt(), at[0] + (b.right * density).toInt(), at[1] + (b.bottom * density).toInt()))
    }

    override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean {
        if (action == AccessibilityNodeInfo.ACTION_CLICK) return performClick()
        return super.performAccessibilityAction(action, arguments)
    }

    private companion object {
        /** The ball's radius, and the shoulders the tab grips the edge with. */
        const val R = 22f
        const val FLARE = 13f
        /** How far its middle sits off the edge, awake and at rest. */
        const val AWAKE = 28f
        const val TUCKED = 2f
        /** How far off an edge a dragged ball's neck still reaches. */
        const val REACH = 34f
        const val IDLE_ALPHA = .55f
        const val IDLE_MS = 2500L
        const val PEEK_MS = 4200L
        const val PEEK_TEXT = 50f
        const val PEEK_MAX = 340f

        const val MARK_H = 50.5f
        const val MARK_X = 40.88f
        const val MARK_Y = 32.25f
        val SHADE = floatArrayOf(10f, 8f, 6f, 4.4f, 3f)
        /** Vector's mark, its three chevrons fainter towards the point. */
        val MARK: List<Pair<Path, Float>> = listOf(
            PathParser.createPathFromPathData("M55.4843,36.6172L44.097,46.9653c-1.8244,1.6579-4.6101,1.6579-6.4345,0L26.2752,36.6172c-0.0033-0.0031-0.0062-0.0066-0.0095-0.0097v7.3533c0,1.2687,0.5363,2.4881,1.4713,3.3454l10.0751,9.2388c0.8394,0.7697,1.9288,1.1936,3.0676,1.1936s2.2283-0.4239,3.0677-1.1936l10.075-9.2387c0.9351-0.8574,1.4713-2.0768,1.4713-3.3455v-7.3533C55.4904,36.6106,55.4875,36.6141,55.4843,36.6172L55.4843,36.6172L55.4843,36.6172z") to 0.25f,
            PathParser.createPathFromPathData("M55.4843,24.3607L44.097,34.7088c-1.8244,1.6579-4.6101,1.6579-6.4345,0L26.2752,24.3607c-0.0033-0.0031-0.0062-0.0066-0.0095-0.0097v7.3533c0,1.2687,0.5363,2.4881,1.4713,3.3454l10.0751,9.2388c0.8394,0.7697,1.9288,1.1936,3.0676,1.1936s2.2283-0.4239,3.0677-1.1936l10.075-9.2387c0.9351-0.8574,1.4713-2.0768,1.4713-3.3455V24.351C55.4904,24.3541,55.4875,24.3576,55.4843,24.3607L55.4843,24.3607L55.4843,24.3607z") to 0.57f,
            PathParser.createPathFromPathData("M51.8584,7.0814c-1.9041,0.0491-3.3974,1.6622-3.3974,3.5669v5.9678c0,1.0008-0.4199,1.9557-1.1575,2.6321l-3.2444,2.975c-0.9003,0.8256-2.0381,1.2402-3.1793,1.253c-1.1412-0.0128-2.279-0.4274-3.1793-1.253l-3.2444-2.975c-0.7377-0.6764-1.1575-1.6313-1.1575-2.6321v-5.9678c0-1.9047-1.4933-3.5178-3.3974-3.5669c-1.9693-0.0508-3.5816,1.5305-3.5816,3.4883v8.6901c0,1.2687,0.5363,2.4881,1.4713,3.3454l10.0751,9.2387c0.8259,0.7574,1.8948,1.174,3.0139,1.1873c1.119-0.0133,2.1879-0.4299,3.0139-1.1873l10.0751-9.2387c0.935-0.8573,1.4713-2.0767,1.4713-3.3454v-8.6901c0-1.9578-1.6124-3.5391-3.5816-3.4883L51.8584,7.0814z") to 1f,
            Path().apply { addCircle(40.8797f, 14.0653f, 4.6062f, Path.Direction.CW) } to 1f,
        )
        val GREEN = markPaint(0xFF2B976C, 0xFF33DB98, 0xFF59FCB3)
        val GREY = markPaint(0xFF7E7E84, 0xFFB4B4BA, 0xFFDCDCE0)
        val FILL = Paint(Paint.ANTI_ALIAS_FLAG)
        val FACE = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
        val LINE = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
        val NAME = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textSize = 12.5f; typeface = Typeface.DEFAULT_BOLD; isSubpixelText = true }
        val WORDS = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textSize = 13f; isSubpixelText = true }
        val INITIAL = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { textSize = 15f; typeface = Typeface.DEFAULT_BOLD; textAlign = Paint.Align.CENTER }

        fun markPaint(vararg up: Long) = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            shader = LinearGradient(0f, 53.75f, 0f, 15.48f, IntArray(up.size) { up[it].toInt() }, null, Shader.TileMode.CLAMP)
        }

        fun mix(a: Float, b: Float, t: Float) = a + (b - a) * t

        fun ink(rgb: Int, a: Float) = Color.argb((255 * a.coerceIn(0f, 1f)).roundToInt(), rgb shr 16 and 255, rgb shr 8 and 255, rgb and 255)
    }
}
