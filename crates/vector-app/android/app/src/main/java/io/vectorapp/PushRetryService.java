package io.vectorapp;

import android.app.job.JobParameters;
import android.app.job.JobService;

/** Asks for the push registration again after one was refused (see {@link VectorPush}). */
public class PushRetryService extends JobService {
    @Override
    public boolean onStartJob(JobParameters params) {
        // The answer comes to VectorPushService, which schedules the next try on another refusal.
        VectorPush.retry(getApplicationContext());
        return false;
    }

    @Override
    public boolean onStopJob(JobParameters params) {
        return false;
    }
}
