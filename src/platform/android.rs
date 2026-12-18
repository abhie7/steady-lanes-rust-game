use macroquad::miniquad::{
    self,
    native::android::{attach_jni_env, ACTIVITY},
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};

pub fn save_path() -> PathBuf {
    // Miniquad owns the activity reference for the lifetime of the render thread.
    unsafe {
        let env = attach_jni_env();
        let api = &**env;
        assert_eq!(
            (api.PushLocalFrame.unwrap())(env, 8),
            0,
            "JNI storage frame"
        );
        let path =
            miniquad::call_object_method!(env, ACTIVITY, "dataDirectory", "()Ljava/lang/String;");
        let text = miniquad::get_utf_str!(env, path);
        (api.PopLocalFrame.unwrap())(env, std::ptr::null_mut());
        PathBuf::from(text).join("preferences.txt")
    }
}

pub fn pulse() {
    // Limit local JNI references even during very long sessions.
    unsafe {
        let env = attach_jni_env();
        let api = &**env;
        if (api.PushLocalFrame.unwrap())(env, 4) == 0 {
            miniquad::call_void_method!(env, ACTIVITY, "pulse", "()V");
            (api.PopLocalFrame.unwrap())(env, std::ptr::null_mut());
        }
    }
}

// The first draw initializes Miniquad's display. Earlier Java callbacks must
// not access it, even when Android resumes before the surface is ready.
static CLOCK: std::sync::LazyLock<super::frame_clock::FrameClock> =
    std::sync::LazyLock::new(Default::default);
static TOUCH_MS: AtomicI64 = AtomicI64::new(0);

pub fn start_clock() {
    CLOCK.start();
}

#[no_mangle]
extern "system" fn Java_app_steadylanes_game_MainActivity_onDisplayFrame(
    _: *mut std::ffi::c_void,
    _: *mut std::ffi::c_void,
    ns: i64,
) {
    if CLOCK.tick(ns) {
        miniquad::window::schedule_update();
    }
}

pub fn frame_seconds(previous: &mut i64) -> f64 {
    let ns = CLOCK.take();
    let last = std::mem::replace(previous, ns);
    if last <= 0 {
        0.
    } else {
        (ns - last).max(0) as f64 * 1e-9
    }
}

#[no_mangle]
extern "system" fn Java_app_steadylanes_game_MainActivity_traceTouch(
    _: *mut std::ffi::c_void,
    _: *mut std::ffi::c_void,
    ms: i64,
) {
    // Measure the oldest touch dispatched before the next game input pass.
    let _ = TOUCH_MS.compare_exchange(0, ms, Ordering::AcqRel, Ordering::Acquire);
}

pub fn take_touch_time() -> i64 {
    TOUCH_MS.swap(0, Ordering::AcqRel)
}

pub fn report_input_timing(ms: i64) {
    if ms == 0 {
        return;
    }
    unsafe {
        let env = attach_jni_env();
        let api = &**env;
        if (api.PushLocalFrame.unwrap())(env, 4) == 0 {
            miniquad::call_void_method!(env, ACTIVITY, "reportInputTiming", "(J)V", ms);
            (api.PopLocalFrame.unwrap())(env, std::ptr::null_mut());
        }
    }
}

pub fn theme_icon(index: usize) {
    unsafe {
        let env = attach_jni_env();
        let api = &**env;
        if (api.PushLocalFrame.unwrap())(env, 4) == 0 {
            miniquad::call_void_method!(env, ACTIVITY, "themeIcon", "(I)V", index as i32);
            (api.PopLocalFrame.unwrap())(env, std::ptr::null_mut());
        }
    }
}

pub fn check_updates() {
    unsafe {
        let env = attach_jni_env();
        miniquad::call_void_method!(env, ACTIVITY, "checkUpdates", "()V");
    }
}

pub fn show_memory() {
    unsafe {
        let env = attach_jni_env();
        miniquad::call_void_method!(env, ACTIVITY, "showMemory", "()V");
    }
}

pub fn open_project() {
    unsafe {
        let env = attach_jni_env();
        miniquad::call_void_method!(env, ACTIVITY, "openProject", "()V");
    }
}
