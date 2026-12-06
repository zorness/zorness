//! Zorness — GPUI-native Android app entry point.
//! Mirrors DSH desktop UI screens (chat, goals, tools, sessions, settings, profiles).

use gpui::*;
use gpui_ui::AppState;

fn main() {
    App::new().run(|cx| {
        let _state = AppState::new().expect("failed to init JS engine");
        cx.render(gpui_ui::render);
    });
}
