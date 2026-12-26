package io.github.thechundertaker.proteusamphitheatrum;

import android.app.Activity;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import android.view.DisplayCutout;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.FrameLayout;

import quad_native.QuadNative;

/** The app's only screen: starts the game and passes on what Android tells it. */
public final class MainActivity extends Activity {
    static {
        System.loadLibrary("proteusamphitheatrum");
    }

    /** The game can start only once in a process. */
    private static boolean started = false;

    /** Hand the running game over to a new screen (src/platform.rs). */
    private static native void takeOver(Activity screen);

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        FrameLayout frame = new FrameLayout(this);
        frame.setBackgroundColor(Color.BLACK);
        frame.setOnApplyWindowInsetsListener(MainActivity::keepClearOfCamera);
        frame.addView(new GameView(this));
        setContentView(frame);
        hideBars();
        if (started) {
            takeOver(this);
        } else {
            started = true;
            startGame();
        }
    }

    private void startGame() {
        try {
            // The game keeps its settings, scores and run under HOME.
            Os.setenv("HOME", getFilesDir().getPath(), true);
        } catch (ErrnoException e) {
            Log.e("Proteusamphitheatrum", "The run can't be saved", e);
        }
        QuadNative.activityOnCreate(this);
    }

    /** Leave the strip with the camera black. */
    private static WindowInsets keepClearOfCamera(View view, WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            DisplayCutout cutout = insets.getDisplayCutout();
            if (cutout == null) {
                view.setPadding(0, 0, 0, 0);
            } else {
                view.setPadding(
                        cutout.getSafeInsetLeft(),
                        cutout.getSafeInsetTop(),
                        cutout.getSafeInsetRight(),
                        cutout.getSafeInsetBottom());
            }
        }
        return insets;
    }

    @SuppressWarnings("deprecation")
    private void hideBars() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController bars = getWindow().getInsetsController();
            if (bars != null) {
                bars.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                bars.hide(WindowInsets.Type.systemBars());
            }
        } else {
            getWindow()
                    .getDecorView()
                    .setSystemUiVisibility(
                            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                                    | View.SYSTEM_UI_FLAG_FULLSCREEN
                                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        // Android brings the bars back after a dialog or another app.
        if (focused) {
            hideBars();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        QuadNative.activityOnResume();
    }

    @Override
    protected void onPause() {
        super.onPause();
        QuadNative.activityOnPause();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        // Android swaps this screen for a new one when the phone's look
        // changes, such as its colours: the game plays on there.
        if (!isChangingConfigurations()) {
            // Otherwise the process ends with the game. The run was saved
            // when the player left (src/autosave.rs).
            System.exit(0);
        }
    }

    /** miniquad asks for this when the game starts and each time it is back. */
    public void setFullScreen(boolean full) {
        if (full) {
            runOnUiThread(this::hideBars);
        }
    }

    /** The player quit from the menu. The game calls this (src/platform.rs). */
    public void quit() {
        runOnUiThread(this::finishAndRemoveTask);
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        int key = event.getKeyCode();
        switch (key) {
            case KeyEvent.KEYCODE_VOLUME_UP:
            case KeyEvent.KEYCODE_VOLUME_DOWN:
            case KeyEvent.KEYCODE_VOLUME_MUTE:
                return super.dispatchKeyEvent(event);
            case KeyEvent.KEYCODE_BACK:
                key = KeyEvent.KEYCODE_ESCAPE;
                break;
            default:
                break;
        }
        if (event.getAction() == KeyEvent.ACTION_UP) {
            QuadNative.surfaceOnKeyUp(key);
        } else if (event.getAction() == KeyEvent.ACTION_DOWN && event.getRepeatCount() == 0) {
            QuadNative.surfaceOnKeyDown(key);
            int character = event.getUnicodeChar();
            if (character > 0) {
                QuadNative.surfaceOnCharacter(character);
            }
        }
        return true;
    }
}
