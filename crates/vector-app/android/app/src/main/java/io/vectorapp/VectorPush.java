package io.vectorapp;

import android.app.Activity;
import android.app.job.JobInfo;
import android.app.job.JobScheduler;
import android.content.ComponentName;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;

import org.unifiedpush.android.connector.UnifiedPush;

import java.util.List;

/**
 * Turning push on and off. A UnifiedPush app the user has (ntfy, Sunup, ...) is used first;
 * without one, FCM's own Web Push endpoint through Play Services, by the distributor this app
 * embeds, except in F-Droid's build, which embeds none. Neither involves a Firebase project.
 */
public final class VectorPush {
    private static final String INSTANCE = "default";
    private static final String GSF_PACKAGE = "com.google.android.gms";

    private static final String PREFS = "vector_push";
    private static final String VAPID = "vapid";
    private static final String DELAY = "retry_delay";
    private static final int RETRY_JOB = 0x5055;
    private static final long FIRST_RETRY_MS = 30_000;
    private static final long LAST_RETRY_MS = 6 * 60 * 60 * 1000L;

    private static volatile boolean asking = false;

    private VectorPush() {}

    /** Ask for an endpoint, which arrives at VectorPushService. False when nothing can give one. */
    public static boolean enable(Activity activity, String vapid) {
        String own = activity.getPackageName();
        List<String> distributors = UnifiedPush.getDistributors(activity);
        boolean external = false;
        for (String d : distributors) {
            if (!d.equals(own)) external = true;
        }
        String current = UnifiedPush.getAckDistributor(activity);
        if (current == null) {
            if (external) {
                for (String d : distributors) {
                    if (!d.equals(own)) {
                        UnifiedPush.saveDistributor(activity, d);
                        break;
                    }
                }
            } else if (playServices(activity)) {
                UnifiedPush.saveDistributor(activity, own);
            } else {
                return false;
            }
        }
        asking = true;
        prefs(activity).edit().putString(VAPID, vapid).apply();
        UnifiedPush.register(activity, INSTANCE, "Vector", vapid);
        return true;
    }

    /**
     * Registers again with the distributor already chosen, as UnifiedPush asks of every app
     * start: an endpoint that moved (an FCM token refresh) arrives at VectorPushService.
     */
    public static void refresh(Context context, String vapid) {
        if (UnifiedPush.getAckDistributor(context) == null) return;
        prefs(context).edit().putString(VAPID, vapid).apply();
        // A refused registration drops the one that works, so none is made without a network.
        if (!online(context)) {
            schedule(context, 0);
            return;
        }
        UnifiedPush.register(context, INSTANCE, "Vector", vapid);
    }

    /**
     * The connector has already dropped the registration and its keys: pushes are lost until
     * another one holds, so it is asked for again, backing off, once there is a network.
     */
    static void failed(Context context) {
        settled();
        SharedPreferences prefs = prefs(context);
        if (prefs.getString(VAPID, null) == null) return;
        long last = prefs.getLong(DELAY, 0);
        long delay = last == 0 ? FIRST_RETRY_MS : Math.min(last * 2, LAST_RETRY_MS);
        prefs.edit().putLong(DELAY, delay).apply();
        schedule(context, delay);
    }

    /** An endpoint arrived: nothing is left to retry. */
    static void registered(Context context) {
        settled();
        prefs(context).edit().remove(DELAY).apply();
        scheduler(context).cancel(RETRY_JOB);
    }

    static void retry(Context context) {
        String vapid = prefs(context).getString(VAPID, null);
        if (vapid == null || UnifiedPush.getSavedDistributor(context) == null) return;
        UnifiedPush.register(context, INSTANCE, "Vector", vapid);
    }

    /** A job, so the retry outlives the process. */
    private static void schedule(Context context, long delay) {
        JobInfo job = new JobInfo.Builder(RETRY_JOB, new ComponentName(context, PushRetryService.class))
                .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                .setMinimumLatency(delay)
                .build();
        scheduler(context).schedule(job);
    }

    private static JobScheduler scheduler(Context context) {
        return (JobScheduler) context.getSystemService(Context.JOB_SCHEDULER_SERVICE);
    }

    private static SharedPreferences prefs(Context context) {
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    private static boolean online(Context context) {
        ConnectivityManager manager = (ConnectivityManager) context.getSystemService(Context.CONNECTIVITY_SERVICE);
        Network network = manager.getActiveNetwork();
        NetworkCapabilities net = network == null ? null : manager.getNetworkCapabilities(network);
        return net != null && net.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED);
    }

    public static void disable(Context context) {
        asking = false;
        prefs(context).edit().clear().apply();
        scheduler(context).cancel(RETRY_JOB);
        UnifiedPush.unregister(context, INSTANCE);
        UnifiedPush.removeDistributor(context);
    }

    /**
     * `on` while the distributor that gave the endpoint is still here, `busy` while one is on its
     * way, `off` when one can be asked for, else `unsupported`.
     */
    public static String status(Context context, boolean registered) {
        // A distributor that is gone (uninstalled, or one this build doesn't embed) is unregistered
        // by the connector here, which withdraws the endpoint through VectorPushService.
        if (registered && UnifiedPush.getAckDistributor(context) != null) return "on";
        if (asking) return "busy";
        for (String d : UnifiedPush.getDistributors(context)) {
            if (!d.equals(context.getPackageName())) return "off";
        }
        return playServices(context) ? "off" : "unsupported";
    }

    /** The distributor answered, with an endpoint or a refusal. */
    static void settled() {
        asking = false;
    }

    private static boolean playServices(Context context) {
        if (!BuildConfig.EMBEDDED_FCM) return false;
        try {
            context.getPackageManager().getPackageInfo(GSF_PACKAGE, 0);
            return true;
        } catch (PackageManager.NameNotFoundException e) {
            return false;
        }
    }
}
