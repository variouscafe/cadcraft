package namsancad.suseona.com;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;
import android.os.Process;

/**
 * Runs in its own process (":restart") so it survives the death of the app's main process: it
 * ends that process, then starts the launch intent, which the system serves with a new process.
 * No UI (a translucent, invisible theme).
 */
public class RestartActivity extends Activity {
    static final String EXTRA_LAUNCH = "launch";
    static final String EXTRA_PID = "pid";

    @Override
    @SuppressWarnings("deprecation") // the typed overload needs API 33; minSdk is 28
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Intent launch = (Intent) getIntent().getParcelableExtra(EXTRA_LAUNCH);
        int pid = getIntent().getIntExtra(EXTRA_PID, -1);
        if (pid > 0 && pid != Process.myPid()) {
            Process.killProcess(pid);
        }
        try {
            // Give the system a moment to notice the old process is gone.
            Thread.sleep(400);
        } catch (InterruptedException ignored) {
            // Starting anyway.
        }
        if (launch != null) {
            startActivity(launch);
        }
        finish();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        // This helper process has nothing left to do.
        Process.killProcess(Process.myPid());
    }
}
