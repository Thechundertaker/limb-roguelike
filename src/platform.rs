//! What a phone needs that a desktop doesn't. Android's side of it is in
//! `android/`: `MainActivity.java` and the manifest.

#[cfg(target_os = "android")]
pub use android::*;
#[cfg(not(target_os = "android"))]
pub use desktop::*;

#[cfg(not(target_os = "android"))]
mod desktop {
    use macroquad::miniquad::conf::Platform;

    pub fn conf() -> Platform {
        Platform::default()
    }

    /// Before the first frame.
    pub fn start() {}

    /// Every frame, once it is known whether the player is `_here`.
    pub fn next_frame(_here: bool) {}

    /// After the player quit.
    pub async fn leave() {}
}

#[cfg(target_os = "android")]
mod android {
    use std::ffi::c_void;

    use macroquad::miniquad::conf::Platform;
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ndk_utils, ACTIVITY};
    use macroquad::miniquad::window::schedule_update;

    /// Where miniquad starts the game on Android.
    #[no_mangle]
    // Clippy takes this for the game calling itself; Android calls it, once.
    #[allow(clippy::main_recursion)]
    extern "C" fn quad_main() {
        crate::main();
    }

    /// `MainActivity.takeOver`: Android swapped the app's screen for a new one
    /// while the game runs. miniquad draws on the new one by itself, but asks
    /// `ACTIVITY` for full screen and to quit.
    #[no_mangle]
    extern "C" fn Java_io_github_thechundertaker_proteusamphitheatrum_MainActivity_takeOver(
        env: *mut ndk_sys::JNIEnv,
        _class: ndk_sys::jclass,
        screen: ndk_sys::jobject,
    ) {
        // Safety: Android passes a valid `env` and `screen`. The old reference
        // is not freed, since the game or the sound library may be using it.
        unsafe {
            if let Some(keep) = (**env).NewGlobalRef {
                ACTIVITY = keep(env, screen);
            }
        }
    }

    /// Frames come only when asked for (`next_frame`). Otherwise the game
    /// would run as fast as it can while another app is on the screen.
    pub fn conf() -> Platform {
        Platform { blocking_event_loop: true, ..Default::default() }
    }

    /// Tell the sound library which app this is; it asks when it looks for a
    /// speaker.
    pub fn start() {
        // Safety: miniquad has set ACTIVITY, a reference that is never freed,
        // before it starts the game, and the app has one Java machine, which
        // outlives it. Android starts the game once per process
        // (`MainActivity.onDestroy`), as `initialize_android_context` asks.
        unsafe {
            let env = attach_jni_env();
            let mut vm = std::ptr::null_mut();
            let found = (**env).GetJavaVM.is_some_and(|get| get(env, &mut vm) == 0);
            if found {
                ndk_context::initialize_android_context(vm.cast::<c_void>(), ACTIVITY.cast::<c_void>());
            }
        }
    }

    /// Ask for the next frame, unless the player went to another app: the
    /// game then sleeps, and macroquad asks when they are back.
    pub fn next_frame(here: bool) {
        if here {
            schedule_update();
        }
    }

    /// Close the app. It ends with the process, so this never returns.
    pub async fn leave() {
        // Safety: as in `start`; `quit` is a method of `MainActivity`.
        unsafe {
            let env = attach_jni_env();
            ndk_utils::call_void_method!(env, ACTIVITY, "quit", "()V");
        }
        loop {
            macroquad::prelude::next_frame().await;
        }
    }
}
