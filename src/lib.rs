mod app;
mod game;
mod input;
mod platform;
mod storage;
mod ui;

use app::{App, Screen};
use game::STEP;
use macroquad::{
    audio::{load_sound_from_bytes, play_sound_once},
    prelude::*,
};

pub fn launch() {
    let conf = Conf {
        window_title: "Steady Lanes".into(),
        window_width: 390,
        window_height: 800,
        high_dpi: true,
        fullscreen: cfg!(any(target_os = "android", target_os = "ios")),
        sample_count: if cfg!(target_os = "android") { 0 } else { 4 },
        window_resizable: true,
        platform: miniquad::conf::Platform {
            swap_interval: Some(1),
            blocking_event_loop: cfg!(target_os = "android"),
            ..Default::default()
        },
        ..Default::default()
    };
    // Sprites and glyphs are quads. Right-size each reusable GPU batch for 512 quads.
    let config = macroquad::conf::Conf {
        miniquad_conf: conf,
        draw_call_vertex_capacity: 2048,
        draw_call_index_capacity: 3072,
        ..Default::default()
    };
    macroquad::Window::from_config(config, play());
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    launch();
}

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn steady_main() {
    launch();
}

#[cfg(target_os = "android")]
static ANDROID_APP: std::sync::Mutex<Option<App>> = std::sync::Mutex::new(None);

#[cfg(target_os = "android")]
#[no_mangle]
extern "system" fn Java_app_steadylanes_game_MainActivity_saveActiveRun(
    _: *mut std::ffi::c_void,
    _: *mut std::ffi::c_void,
) {
    if let Some(app) = ANDROID_APP.lock().unwrap().as_mut() {
        app.checkpoint();
    }
}

async fn play() {
    #[cfg(target_os = "android")]
    platform::start_clock();
    #[cfg(target_os = "android")]
    let mut last_frame = 0;
    simulate_mouse_with_touch(false);
    let subscriber = macroquad::input::utils::register_input_subscriber();
    let mut input = input::Input::default();
    let mut ui = ui::Ui::new();
    let mut app = App::new(platform::save_path(), miniquad::date::now().to_bits());
    #[cfg(target_os = "android")]
    platform::theme_icon(app.prefs.theme);
    let ring = load_sound_from_bytes(include_bytes!("../assets/audio/ring.wav"))
        .await
        .ok();
    let miss = load_sound_from_bytes(include_bytes!("../assets/audio/miss.wav"))
        .await
        .ok();
    #[cfg(all(debug_assertions, target_os = "macos"))]
    if std::env::var_os("STEADY_PREVIEW").is_some() {
        ui.preview(&mut app).await;
        return;
    }
    #[cfg(target_os = "android")]
    {
        app.restore();
        *ANDROID_APP.lock().unwrap() = Some(app);
    }
    let mut lag = 0.;
    loop {
        #[cfg(target_os = "android")]
        let frame = platform::frame_seconds(&mut last_frame);
        #[cfg(not(target_os = "android"))]
        let frame = get_frame_time() as f64;
        #[cfg(target_os = "android")]
        let touch_time = platform::take_touch_time();
        {
            #[cfg(target_os = "android")]
            let mut guard = ANDROID_APP.lock().unwrap();
            #[cfg(target_os = "android")]
            let app = guard.as_mut().unwrap();
            #[cfg(not(target_os = "android"))]
            let app = &mut app;
            ui.layout();
            let previous = app.screen;
            input.handle(app, &ui, subscriber);
            let dt = if previous == app.screen { frame } else { 0. };
            let event = app.advance(dt, &mut lag);
            if event.pickups > 0 || event.mistake.is_some() {
                if app.prefs.haptics {
                    platform::pulse();
                }
                if app.prefs.sound {
                    let cue = if event.mistake.is_some() {
                        &miss
                    } else {
                        &ring
                    };
                    if let Some(sound) = cue {
                        play_sound_once(sound);
                    }
                }
            }
            ui.render(app, (lag / STEP) as f32, input.held_button(), frame as f32);
            #[cfg(target_os = "android")]
            platform::report_input_timing(touch_time);
        }
        next_frame().await;
    }
}
