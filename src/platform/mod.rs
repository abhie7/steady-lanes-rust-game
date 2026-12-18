#[cfg(any(target_os = "android", test))]
mod frame_clock;
#[cfg(not(target_os = "android"))]
use std::path::PathBuf;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::{
    check_updates, frame_seconds, pulse, report_input_timing, save_path, show_memory, start_clock,
    take_touch_time, theme_icon,
};

#[cfg(not(target_os = "android"))]
pub fn save_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(any(target_os = "ios", target_os = "macos"))]
    let dir = home.join("Library/Application Support/Steady Lanes");
    #[cfg(not(any(target_os = "ios", target_os = "macos")))]
    let dir = home.join(".steady-lanes");
    dir.join("preferences.txt")
}

#[cfg(target_os = "ios")]
pub fn pulse() {
    extern "C" {
        fn steady_haptic();
    }
    // Called from the main rendering thread. The iOS host owns UIKit feedback.
    unsafe {
        steady_haptic();
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn pulse() {}

#[cfg(target_os = "ios")]
pub fn theme_icon(index: usize) {
    extern "C" {
        fn steady_theme_icon(index: i32);
    }
    unsafe {
        steady_theme_icon(index as i32);
    }
}
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn theme_icon(_: usize) {}

pub fn open_project(releases: bool) {
    #[cfg(target_os = "ios")]
    {
        extern "C" {
            fn steady_project(releases: i32);
        }
        unsafe {
            steady_project(releases as i32);
        }
    }
    #[cfg(target_os = "android")]
    {
        let _ = releases;
        android::open_project();
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let url = if releases {
            "https://github.com/abhie7/steady-lanes-rust-game/releases/latest"
        } else {
            "https://github.com/abhie7/steady-lanes-rust-game"
        };
        let command = if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(target_os = "windows") {
            "explorer"
        } else {
            "xdg-open"
        };
        let _ = std::process::Command::new(command).arg(url).spawn();
    }
}
