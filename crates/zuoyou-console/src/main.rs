//! zuoyou-console — GPUI desktop frontend for zuoyou-mgr.

mod actions;
mod api;
mod app;
mod models;
mod session;
mod views_bot;
mod views_main;
mod views_subtabs;

use gpui::{
    px, size, App, AppContext, Application, Bounds, WindowBounds, WindowOptions,
};
use gpui_component::{Root, TitleBar};
use gpui_component_assets::Assets;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::api::ApiClient;
use crate::app::Console;

fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "zuoyou_console=info,warn".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let base_url = std::env::var("ZUOYOU_MGR_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:5100".to_string());
    tracing::info!("Using backend: {}", base_url);

    Application::new().with_assets(Assets).run(move |cx: &mut App| {
        // MUST be called before using any gpui-component features.
        gpui_component::init(cx);

        let api = ApiClient::new(base_url.clone());
        let window_bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(window_bounds)),
            // Transparent native titlebar; the custom `TitleBar` widget we
            // render inside the view draws the title + min/max/close buttons
            // (on platforms that use client-side decorations).
            titlebar: Some(TitleBar::title_bar_options()),
            ..Default::default()
        };

        cx.spawn(async move |cx| {
            cx.open_window(window_options, |window, cx| {
                window.set_window_title("Zuoyou Console");
                let view = cx.new(|cx| Console::new(api.clone(), window, cx));
                // Top-level view MUST be wrapped in gpui_component::Root so
                // dropdowns / modals / notifications can be rendered.
                cx.new(|cx| Root::new(view, window, cx))
            })
            .expect("failed to open main window");
        })
        .detach();

        cx.activate(true);
    });
}
