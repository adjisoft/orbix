package com.orbix.game;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.system.ErrnoException;
import android.system.Os;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import quad_native.QuadNative;

/** Full screen with a single drawing surface. Simplified from the MainActivity of miniquad (MIT/Apache-2.0). */
public class MainActivity extends Activity implements SurfaceHolder.Callback {
    static {
        System.loadLibrary("orbix");
    }

    /** Track that the game wants to hear, see src/music.rs. */
    static native int track();
    /** The last short sound, see src/music.rs: its kind in two bits, and above them a counter. */
    static native int cue();

    private final Music music = new Music(this);

    @Override
    public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        SurfaceView view = new SurfaceView(this);
        view.getHolder().addCallback(this);
        view.setOnTouchListener((v, e) -> touch(e));
        setContentView(view);
        setFullScreen(true);
        // Rust reads these as environment variables, so no JNI bridge of our own is needed
        try {
            Os.setenv("ORBIX_DIR", getFilesDir().getAbsolutePath(), true);
            Os.setenv("ORBIX_DEVICE", Build.MANUFACTURER + " " + Build.MODEL + ", Android " + Build.VERSION.RELEASE, true);
        } catch (ErrnoException e) {
            android.util.Log.w("orbix", "setenv", e);
        }
        QuadNative.activityOnCreate(this);
    }

    private static boolean touch(MotionEvent e) {
        int action = e.getActionMasked(), i = e.getActionIndex();
        switch (action) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                QuadNative.surfaceOnTouch(e.getPointerId(i), 2, e.getX(i), e.getY(i));
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                QuadNative.surfaceOnTouch(e.getPointerId(i), 1, e.getX(i), e.getY(i));
                break;
            case MotionEvent.ACTION_MOVE:
            case MotionEvent.ACTION_CANCEL:
                for (int k = 0; k < e.getPointerCount(); k++)
                    QuadNative.surfaceOnTouch(e.getPointerId(k), action == MotionEvent.ACTION_MOVE ? 0 : 3, e.getX(k), e.getY(k));
                break;
        }
        return true;
    }

    /** Gamepad and keyboard. System keys (back, volume) stay with Android. */
    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        if (e.isSystem()) return super.dispatchKeyEvent(e);
        if (e.getAction() == KeyEvent.ACTION_DOWN) QuadNative.surfaceOnKeyDown(e.getKeyCode());
        if (e.getAction() == KeyEvent.ACTION_UP) QuadNative.surfaceOnKeyUp(e.getKeyCode());
        return true;
    }

    @Override public void surfaceCreated(SurfaceHolder h) { QuadNative.surfaceOnSurfaceCreated(h.getSurface()); }
    @Override public void surfaceDestroyed(SurfaceHolder h) { QuadNative.surfaceOnSurfaceDestroyed(h.getSurface()); }
    @Override public void surfaceChanged(SurfaceHolder h, int format, int w, int hgt) { QuadNative.surfaceOnSurfaceChanged(h.getSurface(), w, hgt); }

    @Override protected void onResume() { super.onResume(); music.resume(); QuadNative.activityOnResume(); }
    @Override protected void onPause() { super.onPause(); music.pause(); QuadNative.activityOnPause(); }
    @Override protected void onDestroy() { super.onDestroy(); music.release(); QuadNative.activityOnDestroy(); }

    @Override
    public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) setFullScreen(true);
    }

    /** The back key only minimises the app; the flight goes on when it is opened again. */
    @SuppressWarnings("deprecation")
    @Override
    public void onBackPressed() { moveTaskToBack(true); }

    // --- Called from Rust through JNI (names and signatures are fixed) ---

    @SuppressWarnings("deprecation")
    public void setFullScreen(final boolean on) {
        runOnUiThread(() -> {
            if (Build.VERSION.SDK_INT >= 28)
                getWindow().getAttributes().layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            if (Build.VERSION.SDK_INT >= 30) {
                getWindow().setDecorFitsSystemWindows(false);
                WindowInsetsController c = getWindow().getInsetsController();
                if (c != null) {
                    c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                    c.hide(WindowInsets.Type.systemBars());
                }
            } else {
                getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
            }
        });
    }
    public void showKeyboard(boolean show) {}
    public String getClipboardText() { return null; }

    /** The only text that the game copies is the test report, so offer to share it right away. */
    public void setClipboardText(final String text) {
        runOnUiThread(() -> {
            ((ClipboardManager) getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("Orbix", text));
            Intent send = new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text);
            startActivity(Intent.createChooser(send, "Orbix test report"));
        });
    }
}
