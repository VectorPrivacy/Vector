package io.vectorapp

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

/**
 * NIP-55 external-signer (Amber) bridge. Two transports:
 *
 *  - ContentResolver ([queryContentResolver]) — the silent background hot path
 *    for pre-authorized sign/encrypt/decrypt ops. No Activity, no UI.
 *  - Intent for result ([launch] + [handleActivityResult]) — pairing and the
 *    fallback when a ContentResolver query comes back not-pre-authorized.
 *
 * The native side ([nativeOnSignerResult]) wakes a blocking Rust waiter keyed
 * by the request id we echo through the intent.
 */
object ExternalSigner {
    /** Each request has its own code, the one thing Android hands back however a prompt closes. */
    private const val REQUEST_CODE_BASE = 0x7000
    private const val REQUEST_CODES = 4096

    init {
        System.loadLibrary("vector_app")
    }

    /** Rust-side callback: delivers an intent result JSON to the waiter for [requestId]. */
    @JvmStatic
    external fun nativeOnSignerResult(requestId: Int, resultJson: String)

    /**
     * Launch a signer intent for result. Called from Rust (JNI) on the UI Activity.
     * Empty-string args are treated as absent. `get_public_key` pairing passes an
     * empty [pkg] so the OS resolves the installed signer; every other op pins it.
     * False when no signer is there to open.
     */
    @JvmStatic
    fun launch(
        activity: Activity,
        requestId: Int,
        type: String,
        data: String,
        pubkey: String,
        currentUser: String,
        permsJson: String,
        pkg: String
    ): Boolean {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse("nostrsigner:" + data))
        intent.putExtra("type", type)
        if (pkg.isNotEmpty()) intent.setPackage(pkg)
        // Set both casings: Amethyst/Amber use camelCase `pubKey`, the NIP-55
        // prose says `pubkey`; Amber reads either, so send both for max compat.
        if (pubkey.isNotEmpty()) {
            intent.putExtra("pubKey", pubkey)
            intent.putExtra("pubkey", pubkey)
        }
        if (currentUser.isNotEmpty()) intent.putExtra("current_user", currentUser)
        if (permsJson.isNotEmpty()) intent.putExtra("permissions", permsJson)
        intent.putExtra("id", requestId.toString())
        return try {
            activity.startActivityForResult(intent, REQUEST_CODE_BASE + requestId)
            true
        } catch (_: ActivityNotFoundException) {
            false
        }
    }

    /**
     * Forwarded from MainActivity.onActivityResult. Packages the returned extras into a JSON
     * blob and wakes the native waiter. `rejected` is the signer's word; a prompt that closed
     * without one (back, the signer killed or refusing to open) is `dismissed`.
     */
    @JvmStatic
    fun handleActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        val requestId = requestCode - REQUEST_CODE_BASE
        if (requestId !in 0 until REQUEST_CODES) return
        val obj = JSONObject()
        if (data?.getBooleanExtra("rejected", false) == true) {
            obj.put("rejected", true)
        } else if (resultCode != Activity.RESULT_OK || data == null) {
            obj.put("dismissed", true)
        } else {
            copyReply(data, requestId, obj)
        }
        try {
            nativeOnSignerResult(requestId, obj.toString())
        } catch (_: Throwable) {}
    }

    /** One reply, or our own out of the batch a signer answered in one `results` array. */
    private fun copyReply(data: Intent, requestId: Int, into: JSONObject) {
        val ours = try {
            data.getStringExtra("results")?.let { raw ->
                val all = JSONArray(raw)
                (0 until all.length()).mapNotNull { all.optJSONObject(it) }.firstOrNull { it.optString("id") == requestId.toString() }
            }
        } catch (_: JSONException) {
            null
        }
        fun field(name: String): String? =
            (data.getStringExtra(name) ?: ours?.takeUnless { it.isNull(name) }?.optString(name))?.takeUnless { it.isEmpty() }
        if (ours?.optBoolean("rejected") == true) {
            into.put("rejected", true)
            return
        }
        (field("result") ?: field("signature"))?.let { into.put("result", it) }
        field("event")?.let { into.put("event", it) }
        field("package")?.let { into.put("package", it) }
    }

    /**
     * ContentResolver query for one op. `selection`/`selectionArgs`/`sortOrder`
     * are null; the data goes in the `projection` slot (Amber overloads it as
     * `[payload, counterparty, current_user]`). Returns a small JSON blob — a
     * state the caller must not collapse:
     *   {"result":...,"event":...}   success (read result / event)
     *   {"requires_approval":true}   null OR empty cursor = not remembered;
     *                                escalate to the foreground Intent. NOT a
     *                                rejection, NOT an empty decrypt.
     *   {"rejected":true}            a `rejected` column = a remembered reject;
     *                                hard stop, do NOT relaunch the signer.
     *   {"missing":true}             the paired signer app is gone or disabled.
     *   {"error":"..."}              IPC/exception failure.
     */
    @JvmStatic
    fun queryContentResolver(
        context: Context,
        authority: String,
        arg0: String,
        arg1: String,
        arg2: String
    ): String {
        return try {
            val uri = Uri.parse("content://$authority")
            val projection = arrayOf(arg0, arg1, arg2)
            val cursor = context.contentResolver.query(uri, projection, null, null, null)
                ?: return if (present(context, authority.substringBeforeLast('.'))) "{\"requires_approval\":true}" else "{\"missing\":true}"
            cursor.use { c ->
                if (!c.moveToFirst()) return "{\"requires_approval\":true}"
                // A `rejected` column is Amber's remembered-reject signal.
                if (c.getColumnIndex("rejected") >= 0) return "{\"rejected\":true}"
                val obj = JSONObject()
                val resIdx = c.getColumnIndex("result").takeIf { it >= 0 } ?: c.getColumnIndex("signature")
                if (resIdx >= 0 && !c.isNull(resIdx)) {
                    val s = c.getString(resIdx)
                    if (!s.isNullOrEmpty()) obj.put("result", s)
                }
                val evIdx = c.getColumnIndex("event")
                if (evIdx >= 0 && !c.isNull(evIdx)) {
                    val s = c.getString(evIdx)
                    if (!s.isNullOrEmpty()) obj.put("event", s)
                }
                obj.toString()
            }
        } catch (e: Exception) {
            JSONObject().put("error", e.message ?: "content resolver error").toString()
        }
    }

    private fun present(context: Context, pkg: String): Boolean = try {
        context.packageManager.getApplicationInfo(pkg, 0).enabled
    } catch (_: PackageManager.NameNotFoundException) {
        false
    }

    /** Whether any app can handle the `nostrsigner:` scheme. */
    @JvmStatic
    fun isInstalled(context: Context): Boolean {
        return try {
            val intent = Intent(Intent.ACTION_VIEW, Uri.parse("nostrsigner:"))
            context.packageManager.queryIntentActivities(intent, 0).isNotEmpty()
        } catch (_: Exception) {
            false
        }
    }
}
