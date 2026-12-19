#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

pub use crate::core::{
    bugs, config, database, debug, discovery, hosts, migration, monitor, runtime_installer,
    services, sites, ssl, tray, tunnel, updater, util,
};

use crate::core::CoreState;
use crate::ui::app::NeoApp;
use crate::ui::assets::{register_fonts, NeoAssets};
use gpui::{
    px, size, App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions,
};

fn main() {
    let core = CoreState::init();
    core.spawn_background_watcher();

    Application::new()
        .with_assets(NeoAssets)
        .run(move |cx: &mut App| {
            register_fonts(cx);

            let bounds = Bounds::centered(None, size(px(1260.), px(800.)), cx);
            let core_win = core.clone();
            let _ = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(980.), px(640.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("NeoLocalServer".into()),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    focus: true,
                    show: true,
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| NeoApp::new(core_win, window, cx)),
            );
            cx.activate(true);
        });
}
