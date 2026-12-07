package namsancad.suseona.com;

import android.app.NativeActivity;
import android.content.ClipData;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.widget.Toast;
import android.content.res.Configuration;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;

/**
 * NativeActivity plus the few things Rust cannot do alone: draw edge to edge, report the
 * system-bar / cutout insets and the system language, and keep the status-bar icons readable.
 */
public class MainActivity extends NativeActivity {
    // NativeActivity dlopens the library itself, which does not register it with the class
    // loader; JNI lookups of our native methods need this explicit load (same library, same handle).
    static {
        System.loadLibrary("namsan_cad");
    }

    private static native void nativeInsets(int left, int top, int right, int bottom);

    /** The on-screen keyboard's height from the bottom edge, in pixels (0 when hidden). */
    private static native void nativeIme(int bottom);

    private static native void nativeLocale(boolean korean);

    private static native void nativeNight(boolean night);

    /** Whether the system is restoring an earlier instance (it ended the process, e.g. low memory). */
    private static native void nativeRestored(boolean restored);

    /** A file finished copying into filesDir/inbox (called from a worker thread). */
    private static native void nativeInboxReady();

    /** The Back key or gesture: Rust decides what it closes (sheet, measuring, selection, drawing). */
    private static native void nativeBack();

    private static final int REQ_PICK = 4001;

    /** The app's own theme choice: 0 system, 1 light, 2 dark (the Rust side sets it from the settings). */
    private int themeMode = 0;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // Before the native thread starts: Rust reads it to bring the last drawing back.
        nativeRestored(savedInstanceState != null);
        super.onCreate(savedInstanceState);
        Window window = getWindow();
        window.setStatusBarColor(Color.TRANSPARENT);
        window.setNavigationBarColor(Color.TRANSPARENT);
        if (Build.VERSION.SDK_INT >= 28) {
            window.getAttributes().layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false);
        } else {
            window.getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
        window.getDecorView().setOnApplyWindowInsetsListener((v, insets) -> {
            reportInsets(insets);
            return insets;
        });
        reportLocale();
        applyBarAppearance();
        // targetSdk 33+ apps get Back through the predictive-back dispatcher only (no key event,
        // no onBackPressed); older systems deliver the key event to Rust (winit -> egui) or call
        // onBackPressed below.
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, () -> nativeBack());
        }
        // A launch from "open with" / share; not when the system recreates us (state restored)
        // or restarts us from the recents list, or the same file would open again.
        if (savedInstanceState == null && (getIntent().getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) == 0) {
            handleIntent(getIntent());
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        handleIntent(intent);
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        // Only reached before API 33 (and only when the key event was not consumed natively).
        nativeBack();
    }

    /**
     * Leaves the app: Rust calls this when Back has nothing left to close. The task is finished,
     * and the process is ended shortly after. winit does not stop its event loop when the activity
     * is destroyed (and cannot create a second loop in the same process), so a process left alive
     * would block NativeActivity's onDestroy (an ANR) and could not start the app again.
     */
    public void exitApp() {
        runOnUiThread(this::finishAndRemoveTask);
        // Not on the main thread: its onDestroy would wait for the native thread.
        new Thread(() -> {
            try {
                Thread.sleep(300);
            } catch (InterruptedException ignored) {
                // Ending the process anyway.
            }
            android.os.Process.killProcess(android.os.Process.myPid());
        }, "namsan-exit").start();
    }

    /**
     * Starts the app again in a fresh process (the graphics path that just failed is replaced by
     * the next one at start-up). The work is done by {@link RestartActivity} in its own process,
     * because this process has to die for the new one to start.
     */
    public void restartApp() {
        Intent launch = getPackageManager().getLaunchIntentForPackage(getPackageName());
        if (launch == null) {
            exitApp();
            return;
        }
        launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK);
        Intent restart = new Intent(this, RestartActivity.class);
        restart.putExtra(RestartActivity.EXTRA_LAUNCH, launch);
        restart.putExtra(RestartActivity.EXTRA_PID, android.os.Process.myPid());
        restart.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        runOnUiThread(() -> startActivity(restart));
    }

    /**
     * The system destroys the activity (the developer option "Don't keep activities", or the
     * activity being finished). winit never ends its event loop on destroy and cannot start a
     * second one in the same process, so NativeActivity's own onDestroy would wait on the native
     * thread forever (an ANR) and a later launch would hang on the splash screen. Ending the
     * process here is what the system would do under memory pressure anyway; the next launch
     * starts clean.
     */
    @Override
    protected void onDestroy() {
        if (!isChangingConfigurations()) {
            android.os.Process.killProcess(android.os.Process.myPid());
        }
        super.onDestroy();
    }

    /** Puts text on the clipboard (called from Rust through JNI, on any thread). */
    public void copyText(String text) {
        runOnUiThread(() -> {
            android.content.ClipboardManager cm =
                    (android.content.ClipboardManager) getSystemService(CLIPBOARD_SERVICE);
            if (cm != null) {
                cm.setPrimaryClip(android.content.ClipData.newPlainText("Namsan CAD", text));
            }
        });
    }

    /** Sets how the app is themed (0 system, 1 light, 2 dark) so the system-bar icons match it. */
    public void setThemeMode(int mode) {
        runOnUiThread(() -> {
            themeMode = mode;
            applyBarAppearance();
        });
    }

    /** Locks the screen to its current orientation, or lets it rotate again. */
    public void setRotationLock(boolean lock) {
        runOnUiThread(() -> setRequestedOrientation(lock
                ? android.content.pm.ActivityInfo.SCREEN_ORIENTATION_LOCKED
                : android.content.pm.ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED));
    }

    /**
     * Opens the share sheet for a file Rust exported under filesDir/share (PNG or PDF). The
     * receiver gets read access to that one file through {@link ShareProvider}.
     */
    public void shareFile(String path, String mime, String title) {
        runOnUiThread(() -> {
            File dir = new File(getFilesDir(), "share");
            File f = new File(path);
            try {
                if (!f.getCanonicalPath().startsWith(dir.getCanonicalPath() + File.separator) || !f.isFile()) {
                    return;
                }
            } catch (java.io.IOException e) {
                return;
            }
            Uri uri = new Uri.Builder().scheme("content").authority(ShareProvider.AUTHORITY).appendPath(f.getName()).build();
            Intent send = new Intent(Intent.ACTION_SEND);
            send.setType(mime);
            send.putExtra(Intent.EXTRA_STREAM, uri);
            send.setClipData(ClipData.newRawUri(f.getName(), uri));
            send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            try {
                startActivity(Intent.createChooser(send, title));
            } catch (RuntimeException e) {
                Toast.makeText(this, R.string.share_failed, Toast.LENGTH_LONG).show();
            }
        });
    }

    /** Opens the system document picker (called from Rust through JNI, on any thread). */
    public void pickFile() {
        runOnUiThread(() -> {
            Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            i.addCategory(Intent.CATEGORY_OPENABLE);
            // DWG/DXF have no reliable MIME type across providers, so the picker shows everything.
            i.setType("*/*");
            try {
                startActivityForResult(i, REQ_PICK);
            } catch (RuntimeException e) {
                Toast.makeText(this, R.string.picker_missing, Toast.LENGTH_LONG).show();
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == REQ_PICK && resultCode == RESULT_OK && data != null) {
            List<Uri> uris = new ArrayList<>();
            if (data.getData() != null) {
                uris.add(data.getData());
            }
            copyAll(uris);
        }
    }

    /** ACTION_VIEW (data) and ACTION_SEND (EXTRA_STREAM) from other apps. */
    private void handleIntent(Intent intent) {
        if (intent == null) {
            return;
        }
        String action = intent.getAction();
        List<Uri> uris = new ArrayList<>();
        if (Intent.ACTION_VIEW.equals(action) && intent.getData() != null) {
            uris.add(intent.getData());
        } else if (Intent.ACTION_SEND.equals(action)) {
            @SuppressWarnings("deprecation") // the typed overload needs API 33; minSdk is 28
            Uri stream = (Uri) intent.getParcelableExtra(Intent.EXTRA_STREAM);
            if (stream != null) {
                uris.add(stream);
            } else {
                ClipData clip = intent.getClipData();
                if (clip != null && clip.getItemCount() > 0 && clip.getItemAt(0).getUri() != null) {
                    uris.add(clip.getItemAt(0).getUri());
                }
            }
        }
        if (!uris.isEmpty()) {
            // Handled once: a later config change or relaunch must not replay it.
            setIntent(new Intent(Intent.ACTION_MAIN));
            copyAll(uris);
        }
    }

    /** Copies each document into filesDir/inbox/<n>/<name> on a worker thread, then tells Rust. */
    private void copyAll(List<Uri> uris) {
        final File inbox = new File(getFilesDir(), "inbox");
        new Thread(() -> {
            for (Uri uri : uris) {
                if (copyOne(inbox, uri)) {
                    nativeInboxReady();
                } else {
                    runOnUiThread(() -> Toast.makeText(this, R.string.copy_failed, Toast.LENGTH_LONG).show());
                }
            }
        }, "namsan-inbox").start();
    }

    private boolean copyOne(File inbox, Uri uri) {
        String name = displayName(uri);
        String stamp = String.format("%019d", System.currentTimeMillis() * 1000 + (System.nanoTime() / 1000) % 1000);
        File tmp = new File(inbox, ".tmp-" + stamp);
        File done = new File(inbox, stamp);
        try (InputStream in = getContentResolver().openInputStream(uri)) {
            if (in == null || !(tmp.mkdirs() || tmp.isDirectory())) {
                return false;
            }
            try (OutputStream out = new FileOutputStream(new File(tmp, name))) {
                byte[] buf = new byte[1 << 16];
                int n;
                while ((n = in.read(buf)) > 0) {
                    out.write(buf, 0, n);
                }
            }
            // The folder appears all at once, so Rust never sees a half-written file.
            return tmp.renameTo(done);
        } catch (Exception e) {
            deleteTree(tmp);
            return false;
        }
    }

    private String displayName(Uri uri) {
        String name = null;
        if ("content".equals(uri.getScheme())) {
            try (Cursor c = getContentResolver().query(uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
                if (c != null && c.moveToFirst()) {
                    name = c.getString(0);
                }
            } catch (RuntimeException ignored) {
                // Some providers refuse the query; the last path segment is the fallback.
            }
        }
        if (name == null || name.isEmpty()) {
            name = uri.getLastPathSegment();
        }
        if (name == null || name.isEmpty()) {
            name = "drawing";
        }
        name = name.substring(name.lastIndexOf('/') + 1).replaceAll("[\\\\/:*?\"<>|\\p{Cntrl}]", "_");
        return name.length() > 120 ? name.substring(name.length() - 120) : name;
    }

    private static void deleteTree(File f) {
        File[] kids = f.listFiles();
        if (kids != null) {
            for (File k : kids) {
                deleteTree(k);
            }
        }
        f.delete();
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        reportLocale();
        applyBarAppearance();
    }

    @SuppressWarnings("deprecation")
    private void reportInsets(WindowInsets insets) {
        int left;
        int top;
        int right;
        int bottom;
        if (Build.VERSION.SDK_INT >= 30) {
            android.graphics.Insets i = insets.getInsets(
                    WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            left = i.left;
            top = i.top;
            right = i.right;
            bottom = i.bottom;
        } else {
            left = insets.getSystemWindowInsetLeft();
            top = insets.getSystemWindowInsetTop();
            right = insets.getSystemWindowInsetRight();
            bottom = insets.getSystemWindowInsetBottom();
        }
        nativeInsets(left, top, right, bottom);
        nativeIme(Build.VERSION.SDK_INT >= 30 ? insets.getInsets(WindowInsets.Type.ime()).bottom : 0);
    }

    private void reportLocale() {
        String lang = getResources().getConfiguration().getLocales().get(0).getLanguage();
        nativeLocale("ko".equals(lang));
    }

    /** Dark icons on a light theme, light icons on a dark one (the app's own choice, else the system's). */
    private void applyBarAppearance() {
        boolean systemNight = (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK)
                == Configuration.UI_MODE_NIGHT_YES;
        nativeNight(systemNight);
        boolean night = themeMode == 2 || (themeMode == 0 && systemNight);
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController c = getWindow().getInsetsController();
            if (c != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                c.setSystemBarsAppearance(night ? 0 : mask, mask);
            }
        } else {
            View d = getWindow().getDecorView();
            int f = d.getSystemUiVisibility();
            int light = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                    | (Build.VERSION.SDK_INT >= 26 ? View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR : 0);
            d.setSystemUiVisibility(night ? (f & ~light) : (f | light));
        }
    }
}
