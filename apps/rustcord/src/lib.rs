mod accounts;
mod app;
mod cache;
mod clipboard;
mod file_dialog;
mod i18n;
mod quest_video;
mod registry;
mod rpc;
mod tray;
mod voice_call;
mod camera;
mod golive;
mod audio;
mod backend;
mod browser_locale;
mod demo;
mod diagnostics;
mod emoji;
mod emoji_data;
mod features;
mod login_view;
mod captcha_view;
#[cfg(feature = "memprof")]
mod memprof;
mod embed_view;
mod video_player;
mod net_images;
mod lottie;
mod palette;
mod paths;
mod presence;
mod shortcodes;
mod spellcheck;
mod highlight;
mod hotkey;
#[cfg(target_os = "linux")]
mod linux;
mod markdown;
mod media_copy;
mod store;
mod style;
mod system_fonts;
mod ui;
mod updater;
mod video;
mod window_frame;
mod window_place;

use eframe::egui;

/// mimalloc hands freed memory back to Windows (the default heap mostly
/// keeps it), so the big burst while loading 100+ servers doesn't stay
/// resident for the rest of the session.
#[cfg(all(not(feature = "memprof"), not(target_os = "android")))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
#[cfg(feature = "memprof")]
#[global_allocator]
static GLOBAL: memprof::Prof = memprof::Prof;

/// Window / taskbar icon: the blurple "R" (the .exe gets it from rustcord.rc).
fn app_icon() -> egui::IconData {
    match image::load_from_memory(include_bytes!("../assets/icon-256.png")) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            egui::IconData { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() }
        }
        Err(_) => egui::IconData::default(),
    }
}

fn run_with_options(mut options: eframe::NativeOptions, demo: bool) -> eframe::Result<()> {
    // Before anything (the log, the saved accounts) is written there.
    cache::make_folders_private();
    #[cfg(target_os = "linux")]
    linux::prefer_x11();
    diagnostics::tune_allocator();
    diagnostics::init();
    #[cfg(target_os = "linux")]
    linux::init();
    diagnostics::close_other_instances();
    diagnostics::idle::start();
    i18n::init();
    // The network thread and the saved login's session start now, while the
    // window, its GPU context and the fonts are being set up.
    let backend = backend::Backend::spawn(demo);
    let launch = app::Launch::begin(&backend, demo);

    let viewport = egui::ViewportBuilder::default()
        .with_title(if demo { "RustCord (demo)" } else { "RustCord" })
        // Linux: matches rustcord.desktop, so the dock shows RustCord's icon.
        .with_app_id("rustcord")
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([940.0, 560.0])
        .with_icon(app_icon());
    // Discord's desktop app draws its own title bar. On macOS it keeps the
    // window's traffic lights, over the left end of that bar. On Windows it
    // can be Windows' own instead (see window_frame.rs).
    #[cfg(not(target_os = "macos"))]
    let viewport = viewport.with_decorations(cfg!(windows) && features::windows_title_bar(paths::config_dir().as_deref()));
    #[cfg(target_os = "macos")]
    let viewport = viewport.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false);
    options.viewport = viewport;

    let result = eframe::run_native(
        "RustCord",
        options,
        Box::new(move |cc| {
            #[cfg(target_os = "linux")]
            {
                linux::keep_x_errors_apart(cc);
                linux::wake_on_quit_request(&cc.egui_ctx);
            }
            #[cfg(target_os = "macos")]
            tray::add_edit_menu();
            Ok(Box::new(app::RustCord::new(cc, demo, backend, launch)))
        }),
    );
    // No icon left behind in the notification area.
    tray::remove();
    match &result {
        Ok(()) => log::info!("RustCord exited normally (window closed)"),
        Err(e) => log::error!("RustCord exited with an error: {e}"),
    }
    result
}

pub fn run_desktop() -> eframe::Result<()> {
    // The uninstaller's "delete my saved login": end every saved session at
    // Discord and forget it, with no window.
    if std::env::args().any(|a| a == "--logout-all") {
        cache::make_folders_private();
        accounts::log_out_all();
        return Ok(());
    }
    let demo = std::env::args().any(|a| a == "--demo");
    run_with_options(eframe::NativeOptions::default(), demo)
}

#[cfg(target_os = "android")]
#[no_mangle]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    if let Some(dir) = app.internal_data_path() {
        paths::set_android_data_dir(dir);
    }
    let app_clone = app.clone();
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app_clone);
        })),
        ..Default::default()
    };
    let _ = run_with_options(options, false);
}
