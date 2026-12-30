package io.vectorapp.ui

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Rect
import android.hardware.display.DisplayManager
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.text.InputType
import android.text.Selection
import android.text.SpannableStringBuilder
import android.text.TextUtils
import android.text.Spanned
import android.text.style.UnderlineSpan
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.ExtractedText
import android.view.inputmethod.ExtractedTextRequest
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputContentInfo
import android.view.inputmethod.InputMethodManager
import java.io.ByteArrayOutputStream
import java.io.InputStream

/**
 * The surface GPUI draws into, and the keyboard's way into GPUI's text fields: the keyboard edits
 * [field], a copy of the focused field, and each edit goes to GPUI as the copy's new state.
 */
@SuppressLint("ViewConstructor")
class VectorView(context: Context) : SurfaceView(context), SurfaceHolder.Callback {
    private companion object {
        /** GPUI sends these only when they change, so they outlive a recreated view. */
        var options = 0
    }

    var field = SpannableStringBuilder()
        private set
    private val imm = context.getSystemService(InputMethodManager::class.java)
    private var serial = 0
    private var revision = 0
    /** The keyboard's request to be told of every change. */
    var monitor: Int? = null
    private var reported: List<Any>? = null
    private val composing = UnderlineSpan()
    private val access = context.getSystemService(AccessibilityManager::class.java)

    private val nodes = object : AccessibilityNodeProvider() {
        override fun createAccessibilityNodeInfo(virtualViewId: Int): AccessibilityNodeInfo? =
            Bridge.nativeA11yNode(this@VectorView, virtualViewId)

        override fun findFocus(focus: Int): AccessibilityNodeInfo? = Bridge.nativeA11yFocus(this@VectorView, focus)

        override fun performAction(virtualViewId: Int, action: Int, arguments: Bundle?) =
            Bridge.nativeA11yAction(this@VectorView, virtualViewId, action, arguments)
    }

    init {
        holder.addCallback(this)
        isFocusable = true
        isFocusableInTouchMode = true
        // This view is the whole window: Android's own highlight would veil all of it after a key press.
        defaultFocusHighlightEnabled = false
        access?.addAccessibilityStateChangeListener { on -> if (!on) Bridge.nativeA11yOff() }
        addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> claimEdges() }
    }

    /** The rail's left-edge pull (top, bottom) in this view's pixels, while one shows. */
    private var leftPull: Pair<Int, Int>? = null

    /** `top`..`bottom` in GPUI's pixels; none to release it. */
    fun claimLeft(span: Pair<Float, Float>?) {
        val density = resources.displayMetrics.density
        leftPull = span?.let { (top, bottom) -> (top * density).toInt() to (bottom * density).toInt() }
        claimEdges()
    }

    /**
     * Vector draws its own side swipes (the Communities rail, swipe to reply), so the system back
     * gesture gives way along both side edges as far as Android allows: 200dp of height a side. On
     * the left it sits on the rail's pull tab while one shows, else where a thumb swipes.
     */
    private fun claimEdges() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q || width == 0 || height == 0) return
        val density = resources.displayMetrics.density
        val band = (200 * density).toInt().coerceAtMost(height)
        val edge = (48 * density).toInt()
        val thumb = (height * 2 / 5 - band / 2).coerceIn(0, height - band)
        val left = leftPull?.let { (top, bottom) -> ((top + bottom) / 2 - band / 2).coerceIn(0, height - band) } ?: thumb
        systemGestureExclusionRects = listOf(
            Rect(0, left, edge, left + band),
            Rect(width - edge, thumb, width, thumb + band),
        )
    }

    override fun getAccessibilityNodeProvider(): AccessibilityNodeProvider = nodes

    /** Explore by touch arrives as hover; a mouse's hover, with no screen reader on, is not for it. */
    override fun dispatchHoverEvent(event: MotionEvent): Boolean {
        if (access?.isTouchExplorationEnabled == true && Bridge.nativeA11yHover(this, event.action, event.x, event.y)) {
            return true
        }
        return super.dispatchHoverEvent(event)
    }

    private var rate = 0f
    private val rest = Runnable { askRate(0f) }

    /** The display rate motion wants. A screen at rest goes back to Android's own choice, for the battery. */
    fun moving(hz: Float) {
        removeCallbacks(rest)
        postDelayed(rest, 3000)
        askRate(hz)
    }

    private fun askRate(hz: Float) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R || hz == rate || !holder.surface.isValid) return
        rate = hz
        holder.surface.setFrameRate(hz, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT)
    }

    private val displays = context.getSystemService(DisplayManager::class.java)
    private var told = 0f to 0f
    private val screens = object : DisplayManager.DisplayListener {
        override fun onDisplayAdded(id: Int) = Unit
        override fun onDisplayRemoved(id: Int) = Unit
        override fun onDisplayChanged(id: Int) {
            if (id == display?.displayId) tellRefresh()
        }
    }

    private fun tellRefresh() {
        val screen = display ?: return
        val mode = screen.mode
        val fastest = screen.supportedModes
            .filter { it.physicalWidth == mode.physicalWidth && it.physicalHeight == mode.physicalHeight }
            .maxOfOrNull { it.refreshRate } ?: mode.refreshRate
        val now = screen.refreshRate to fastest
        if (now == told) return
        told = now
        Bridge.nativeRefresh(now.first, now.second)
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        displays?.registerDisplayListener(screens, handler)
        tellRefresh()
    }

    override fun onDetachedFromWindow() {
        displays?.unregisterDisplayListener(screens)
        removeCallbacks(rest)
        super.onDetachedFromWindow()
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        rate = 0f
        Bridge.nativeSurfaceCreated(holder.surface)
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) =
        Bridge.nativeSurfaceChanged(width, height)

    override fun surfaceDestroyed(holder: SurfaceHolder) = Bridge.nativeSurfaceDestroyed()

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> touch(event, event.actionIndex, 0)
            MotionEvent.ACTION_MOVE -> for (i in 0 until event.pointerCount) {
                // The samples batched since the last frame, so velocity sees every one.
                for (h in 0 until event.historySize) {
                    Bridge.nativeTouch(
                        event.getPointerId(i), 1, event.getHistoricalX(i, h), event.getHistoricalY(i, h),
                        event.getHistoricalPressure(i, h), event.getHistoricalEventTime(h) * 1_000_000,
                    )
                }
                touch(event, i, 1)
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> touch(event, event.actionIndex, 2)
            MotionEvent.ACTION_CANCEL -> for (i in 0 until event.pointerCount) touch(event, i, 3)
            else -> return false
        }
        return true
    }

    private fun touch(event: MotionEvent, index: Int, phase: Int) {
        if (phase == 0) deleting = false
        val time = if (Build.VERSION.SDK_INT >= 34) event.eventTimeNanos else event.eventTime * 1_000_000
        Bridge.nativeTouch(event.getPointerId(index), phase, event.getX(index), event.getY(index), event.getPressure(index), time)
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean = key(true, event) || super.onKeyDown(keyCode, event)

    override fun onKeyUp(keyCode: Int, event: KeyEvent): Boolean = key(false, event) || super.onKeyUp(keyCode, event)

    private fun key(down: Boolean, event: KeyEvent): Boolean {
        if (event.isSystem) return false
        if (down) deleting = event.keyCode == KeyEvent.KEYCODE_DEL || event.keyCode == KeyEvent.KEYCODE_FORWARD_DEL
        Bridge.nativeKey(down, event.keyCode, event.getUnicodeChar(event.metaState), event.getUnicodeChar(0), event.metaState, event.repeatCount)
        return true
    }

    /**
     * The field's next change comes from a Backspace or Delete key. A keyboard sends those itself
     * while one is held, and restarting it would end the hold after one character.
     */
    var deleting = false

    /** A GPUI field has focus. Without one a stray key mustn't bring the keyboard back. */
    private var editing = false

    override fun onCheckIsTextEditor() = editing

    override fun onCreateInputConnection(info: EditorInfo): InputConnection? {
        if (!editing) return null
        monitor = null
        val action = options shr 4 and 0xF
        var type = InputType.TYPE_CLASS_TEXT
        if (options and 1 != 0) type = type or InputType.TYPE_TEXT_FLAG_AUTO_CORRECT
        if (options and 2 == 0) type = type or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        type = type or when (options shr 2 and 3) {
            1 -> InputType.TYPE_TEXT_FLAG_CAP_WORDS
            2 -> InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            3 -> InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS
            else -> 0
        }
        // No action of its own: Enter is a key, and the field takes many lines.
        if (action <= 1) type = type or InputType.TYPE_TEXT_FLAG_MULTI_LINE
        val secret = options and 512 != 0
        val numbers = options and 256 != 0
        info.inputType = when {
            numbers -> InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_VARIATION_PASSWORD
            secret -> InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
            else -> type
        }
        var flags = EditorInfo.IME_FLAG_NO_FULLSCREEN or EditorInfo.IME_FLAG_NO_EXTRACT_UI
        if ((numbers || secret) && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) flags = flags or EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING
        info.imeOptions = flags or when (action) {
            2 -> EditorInfo.IME_ACTION_DONE
            3 -> EditorInfo.IME_ACTION_GO
            4 -> EditorInfo.IME_ACTION_NEXT
            5 -> EditorInfo.IME_ACTION_PREVIOUS
            6 -> EditorInfo.IME_ACTION_SEARCH
            7 -> EditorInfo.IME_ACTION_SEND
            else -> EditorInfo.IME_ACTION_NONE
        }
        // Offers the keyboard's GIFs and stickers, and its recent screenshots.
        if (options and 1024 != 0) info.contentMimeTypes = PICTURES
        info.initialSelStart = Selection.getSelectionStart(field)
        info.initialSelEnd = Selection.getSelectionEnd(field)
        // A keyboard shifts its first letter by this, before it asks the connection anything.
        info.initialCapsMode = TextUtils.getCapsMode(field, maxOf(info.initialSelStart, 0), info.inputType)
        return KeyboardConnection(this)
    }

    /** Reads a picture the keyboard hands over into memory, for the field it was picked in. */
    fun receive(content: InputContentInfo, flags: Int): Boolean {
        val description = content.description
        val mime = PICTURES.firstOrNull { description.hasMimeType(it) } ?: return false
        val granted = flags and InputConnection.INPUT_CONTENT_GRANT_READ_URI_PERMISSION != 0
        if (granted && runCatching { content.requestPermission() }.isFailure) return false
        val into = field
        val resolver = context.contentResolver
        // Off the main thread: a keyboard may still be fetching the file it names.
        Thread {
            val bytes = runCatching { resolver.openInputStream(content.contentUri)?.use(::readPicture) }.getOrNull()
            if (granted) content.releasePermission()
            if (bytes != null) post { if (into === field) Bridge.nativeImePicture(bytes, mime) }
        }.start()
        return true
    }

    /** Null past what a keyboard's GIF or sticker could weigh. */
    private fun readPicture(input: InputStream): ByteArray? {
        val out = ByteArrayOutputStream()
        val chunk = ByteArray(64 * 1024)
        while (true) {
            val n = input.read(chunk)
            if (n < 0) return out.toByteArray()
            if (out.size() + n > PICTURE_LIMIT) return null
            out.write(chunk, 0, n)
        }
    }

    fun showKeyboard() {
        removeCallbacks(hiding)
        if (!editing) {
            editing = true
            imm.restartInput(this)
        }
        requestFocus()
        // Android drops the request from a window without focus, as at launch.
        wanted = !hasWindowFocus()
        if (!wanted) raise()
    }

    /** A keyboard asked for before the window had focus. */
    private var wanted = false

    private fun raise() {
        // Android 11 ends a hide's slide by closing the keyboard again, whatever was asked since.
        val sliding = hiddenAt + 500 - SystemClock.uptimeMillis()
        if (sliding > 0) {
            removeCallbacks(raiseAgain)
            postDelayed(raiseAgain, sliding)
        }
        if (imm.showSoftInput(this, 0)) return
        // The input method has lost track of this view: start over and ask once more.
        imm.restartInput(this)
        post { if (editing) imm.showSoftInput(this, 0) }
    }

    override fun onWindowFocusChanged(hasWindowFocus: Boolean) {
        super.onWindowFocusChanged(hasWindowFocus)
        // Android puts the keyboard away with the app. An unlock screen is nothing without one.
        val unlocking = editing && options and (256 or 512) != 0
        if (!hasWindowFocus || !(wanted || unlocking)) return
        wanted = false
        // Posted: the input method takes up the view after this returns.
        post { if (editing) raise() }
    }

    /** Waits a few frames: a field that replaces another one keeps the keyboard up. */
    fun hideKeyboard() {
        wanted = false
        removeCallbacks(hiding)
        postDelayed(hiding, 50)
    }

    private var hiddenAt = -1000L
    private val hiding = Runnable { hideNow() }
    private val raiseAgain = Runnable { if (editing) imm.showSoftInput(this, 0) }

    private fun hideNow() {
        hiddenAt = SystemClock.uptimeMillis()
        imm.hideSoftInputFromWindow(windowToken, 0)
        if (editing) {
            editing = false
            imm.restartInput(this)
        }
    }

    fun setInputOptions(next: Int) {
        if (options != next) {
            options = next
            imm.restartInput(this)
        }
    }

    /**
     * Another GPUI field has focus. It gets a copy of its own: a keyboard mid-word finishes that
     * word in the copy it was typing in, which would otherwise put it in this field.
     */
    fun newField(serial: Int) {
        this.serial = serial
        field = SpannableStringBuilder()
        fresh = true
    }

    private var fresh = false

    /** GPUI's field. It wins over edits GPUI has not heard yet: those come back rebased on it. */
    fun setTextState(text: String, selStart: Int, selEnd: Int, compStart: Int, compEnd: Int, revision: Int) {
        this.revision = revision
        val changed = fresh || field.toString() != text
        // A keyboard mid-word holds its own idea of the text, which a restart resets. Not for its own
        // key, nor around an emptied field: the new selection tells it, and a restart drops the next key.
        if (fresh) emptiedAt = -STALE_MS
        val late = SystemClock.uptimeMillis() - emptiedAt < STALE_MS
        val restart = fresh || (changed && !deleting && text.isNotEmpty() && !late)
        if (changed && text.isEmpty() && !restart && !deleting) {
            emptied = composingText()
            emptiedAt = SystemClock.uptimeMillis()
        }
        fresh = false
        if (changed) field.replace(0, field.length, text)
        Selection.setSelection(field, selStart.coerceIn(0, field.length), selEnd.coerceIn(0, field.length))
        BaseInputConnection.removeComposingSpans(field)
        if (compStart >= 0 && compEnd > compStart && compEnd <= field.length) {
            field.setSpan(composing, compStart, compEnd, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE or Spanned.SPAN_COMPOSING)
        }
        reported = state()
        if (restart) {
            imm.restartInput(this)
        } else {
            imm.updateSelection(this, selStart, selEnd, compStart, compEnd)
            tellMonitor()
        }
    }

    private var emptied: String? = null
    private var emptiedAt = -STALE_MS

    private fun composingText(): String? {
        val start = BaseInputConnection.getComposingSpanStart(field)
        val end = BaseInputConnection.getComposingSpanEnd(field)
        return if (start in 0 until end) field.substring(start, end) else null
    }

    /** A word sent off the keyboard's hands can still be in an edit it made before it heard. */
    fun unsent(text: CharSequence?): CharSequence? {
        val word = emptied ?: return text
        val late = SystemClock.uptimeMillis() - emptiedAt > STALE_MS
        if (late || text == null || !text.startsWith(word) || (word.length < 2 && text.length == word.length)) {
            emptied = null
            return text
        }
        return text.subSequence(word.length, text.length)
    }

    fun extracted(of: CharSequence) = ExtractedText().apply {
        text = of.toString()
        selectionStart = Selection.getSelectionStart(of)
        selectionEnd = Selection.getSelectionEnd(of)
        partialStartOffset = -1
        partialEndOffset = -1
    }

    private fun tellMonitor() {
        monitor?.let { imm.updateExtractedText(this, it, extracted(field)) }
    }

    private fun state(): List<Any> = listOf(
        field.toString(),
        Selection.getSelectionStart(field),
        Selection.getSelectionEnd(field),
        BaseInputConnection.getComposingSpanStart(field),
        BaseInputConnection.getComposingSpanEnd(field),
    )

    /** After the keyboard's edit (or its batch of them), GPUI gets the field as it now stands. */
    fun edited() {
        val now = state()
        if (now == reported) return
        reported = now
        deleting = false
        serial += 1
        Bridge.nativeImeState(now[0] as String, now[1] as Int, now[2] as Int, now[3] as Int, now[4] as Int, serial, revision)
        // As EditText does. A keyboard only takes in an emptied field if it knew where its cursor was.
        imm.updateSelection(this, now[1] as Int, now[2] as Int, now[3] as Int, now[4] as Int)
        tellMonitor()
    }
}

// Longer than an edit takes to arrive, shorter than typing the same word again.
private const val STALE_MS = 150L

private val PICTURES = arrayOf("image/gif", "image/webp", "image/png", "image/jpeg")
private const val PICTURE_LIMIT = 64 * 1024 * 1024

/** The keyboard's editor over [VectorView.field]: the platform's own, reporting each edit. */
class KeyboardConnection(private val view: VectorView) : BaseInputConnection(view, true) {
    private val field = view.field
    private var batch = 0

    override fun getEditable() = field

    // The base connection answers null, and some keyboards then trust their own memory of the text.
    override fun getExtractedText(request: ExtractedTextRequest?, flags: Int): ExtractedText {
        if (flags and InputConnection.GET_EXTRACTED_TEXT_MONITOR != 0) view.monitor = request?.token
        return view.extracted(field)
    }

    private fun report() {
        if (field === view.field) view.edited()
    }

    override fun beginBatchEdit(): Boolean {
        batch += 1
        return true
    }

    override fun endBatchEdit(): Boolean {
        if (batch > 0) batch -= 1
        if (batch == 0) report()
        return batch > 0
    }

    private fun <T> edit(result: T): T {
        if (batch == 0) report()
        return result
    }

    override fun commitText(text: CharSequence?, newCursorPosition: Int) =
        edit(super.commitText(view.unsent(text), newCursorPosition))

    override fun setComposingText(text: CharSequence?, newCursorPosition: Int) =
        edit(super.setComposingText(view.unsent(text), newCursorPosition))

    override fun setComposingRegion(start: Int, end: Int) = edit(super.setComposingRegion(start, end))

    override fun finishComposingText() = edit(super.finishComposingText())

    override fun deleteSurroundingText(beforeLength: Int, afterLength: Int) =
        edit(super.deleteSurroundingText(beforeLength, afterLength))

    override fun deleteSurroundingTextInCodePoints(beforeLength: Int, afterLength: Int) =
        edit(super.deleteSurroundingTextInCodePoints(beforeLength, afterLength))

    override fun setSelection(start: Int, end: Int) = edit(super.setSelection(start, end))

    override fun commitContent(inputContentInfo: InputContentInfo, flags: Int, opts: Bundle?) =
        field === view.field && view.receive(inputContentInfo, flags)

    override fun performEditorAction(actionCode: Int): Boolean {
        // The word still being composed is part of what is submitted.
        finishComposingText()
        view.deleting = false
        Bridge.nativeImeAction(actionCode)
        return true
    }
}
