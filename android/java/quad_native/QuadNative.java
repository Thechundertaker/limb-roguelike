package quad_native;

import android.view.Surface;

/**
 * The calls into the game. miniquad (src/native/android.rs) has the other end
 * and finds them by these names, so the package and the class keep theirs.
 */
public final class QuadNative {
    /** What a finger did, as surfaceOnTouch numbers it. */
    public static final int MOVED = 0;
    public static final int LIFTED = 1;
    public static final int LANDED = 2;
    public static final int LOST = 3;

    private QuadNative() {}

    public static native void activityOnCreate(Object activity);

    public static native void activityOnResume();

    public static native void activityOnPause();

    public static native void activityOnDestroy();

    public static native void surfaceOnSurfaceCreated(Surface surface);

    public static native void surfaceOnSurfaceDestroyed(Surface surface);

    public static native void surfaceOnSurfaceChanged(Surface surface, int width, int height);

    public static native void surfaceOnTouch(int finger, int what, float x, float y);

    public static native void surfaceOnKeyDown(int keyCode);

    public static native void surfaceOnKeyUp(int keyCode);

    public static native void surfaceOnCharacter(int character);
}
