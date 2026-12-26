package io.github.thechundertaker.proteusamphitheatrum;

import android.annotation.SuppressLint;
import android.content.Context;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;

import quad_native.QuadNative;

/** What the game draws on, and where fingers land. */
@SuppressLint("ViewConstructor")
final class GameView extends SurfaceView implements SurfaceHolder.Callback {
    /** Milliseconds: a few frames. */
    private static final long LAST_FRAME = 60;

    GameView(Context context) {
        super(context);
        getHolder().addCallback(this);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        QuadNative.surfaceOnSurfaceCreated(holder.getSurface());
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        QuadNative.surfaceOnSurfaceChanged(holder.getSurface(), width, height);
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        // The game draws one more frame after onPause, saves in it and then
        // sleeps. Without a surface to draw that frame on it would never
        // sleep, and empty the battery behind the next app.
        SystemClock.sleep(LAST_FRAME);
        QuadNative.surfaceOnSurfaceDestroyed(holder.getSurface());
    }

    @SuppressLint("ClickableViewAccessibility")
    @Override
    public boolean onTouchEvent(MotionEvent event) {
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                tell(event, event.getActionIndex(), QuadNative.LANDED);
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                tell(event, event.getActionIndex(), QuadNative.LIFTED);
                break;
            case MotionEvent.ACTION_MOVE:
                tellAll(event, QuadNative.MOVED);
                break;
            case MotionEvent.ACTION_CANCEL:
                tellAll(event, QuadNative.LOST);
                break;
            default:
                break;
        }
        return true;
    }

    private static void tellAll(MotionEvent event, int what) {
        for (int i = 0; i < event.getPointerCount(); i++) {
            tell(event, i, what);
        }
    }

    private static void tell(MotionEvent event, int index, int what) {
        QuadNative.surfaceOnTouch(event.getPointerId(index), what, event.getX(index), event.getY(index));
    }
}
