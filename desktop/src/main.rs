//! Minimal GPUI desktop shell that calls `demo-core` directly.

use gpui::{
    App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};
use gpui_platform::application;

struct DemoDesktop {
    greeting: SharedString,
    count: u32,
}

impl DemoDesktop {
    fn new() -> Self {
        Self {
            greeting: demo_core::greet("World".to_owned()).into(),
            count: demo_core::get_count(),
        }
    }
}

impl Render for DemoDesktop {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0x0010_1418))
            .text_color(rgb(0x00f4_f7fb))
            .child(
                div()
                    .text_3xl()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(self.greeting.clone()),
            )
            .child(
                div()
                    .text_lg()
                    .text_color(rgb(0x00a9_b4c2))
                    .child(format!("Count: {}", self.count)),
            )
            .child(
                div()
                    .id("increment-button")
                    .px_5()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(0x002f_81f7))
                    .text_color(rgb(0x00ff_ffff))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(0x004b_96ff)))
                    .active(|style| style.bg(rgb(0x001f_6feb)))
                    .child("Increment")
                    .on_click(cx.listener(|this, _event: &gpui::ClickEvent, _window, cx| {
                        this.count = demo_core::increment();
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(480.0), px(320.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Demo — Cross-Platform Rust".into()),
                ..Default::default()
            }),
            app_id: Some("com.example.demokit.desktop".to_owned()),
            ..Default::default()
        };
        cx.open_window(options, |_window, cx| cx.new(|_cx| DemoDesktop::new()))
            .expect("the desktop window should open");
        cx.activate(true);
    });
}
