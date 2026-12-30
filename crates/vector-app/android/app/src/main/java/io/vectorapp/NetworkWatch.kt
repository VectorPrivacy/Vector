package io.vectorapp

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network

/**
 * Tells core when the system lets Vector use a network, so it stops redialling relays it can't
 * reach (doze, no signal) and redials the moment it can.
 */
object NetworkWatch : ConnectivityManager.NetworkCallback() {
    private var started = false

    init {
        System.loadLibrary("vector_app")
    }

    @JvmStatic
    private external fun nativeNetwork(usable: Boolean)

    @Synchronized
    fun start(context: Context) {
        if (started) return
        val manager = context.applicationContext.getSystemService(ConnectivityManager::class.java) ?: return
        // No callback comes while there is no network at all.
        if (manager.activeNetwork == null) nativeNetwork(false)
        manager.registerDefaultNetworkCallback(this)
        started = true
    }

    override fun onAvailable(network: Network) = nativeNetwork(true)

    override fun onLost(network: Network) = nativeNetwork(false)

    // Android 10 up; follows onAvailable with where the app stands.
    override fun onBlockedStatusChanged(network: Network, blocked: Boolean) = nativeNetwork(!blocked)
}
