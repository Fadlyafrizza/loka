use gpui_kit::*;

use gpui_kit::assets::AllAssets;

mod components;
mod styles;
mod views;

use views::dashboard::Dashboard;

fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1800.), px(980.)), cx);

    return WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        ..gpui_kit::component::TitleBar::window_options()
    };
}

fn main() {
    application().with_assets(AllAssets).run(|cx| {
        init(cx);

        open_window(window_options(cx), cx, |_, cx| cx.new(|_| Dashboard::new()))
            .detach_and_log_err(cx);
    });
}
