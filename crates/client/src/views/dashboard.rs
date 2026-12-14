use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::dashboard_content::DashboardContent;
use crate::styles::colors::{white_milk, white_milk_dark, white_milk_hover};

pub struct Dashboard {
    active: usize,
    should_move: bool,
}

impl Dashboard {
    pub fn new() -> Self {
        Self {
            active: 0,
            should_move: false,
        }
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let top_items = [
            ("Chat", IconName::MessageCircle),
            ("Telepon", IconName::Phone),
            ("Pilih Obrolan", IconName::CircleCheck),
            ("Pesan Berbintang", IconName::Star),
        ];

        let bottom_items = [("Media", IconName::Archive), ("Profile", IconName::User)];

        div()
            .flex()
            .flex_col()
            .size_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.should_move = !window.default_prevented();
                    if this.should_move {
                        gpui_kit::component::GlobalState::suppress_text_selection(cx);
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.should_move = false;
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                if event.pressed_button != Some(MouseButton::Left) {
                    this.should_move = false;
                    return;
                }

                if this.should_move {
                    this.should_move = false;
                    gpui_kit::base::TextSelection::end(window, cx);
                    cx.stop_active_drag(window);
                    window.start_window_move();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .child(
                        // Navigation Item
                        div()
                            .max_w(px(620.))
                            .flex()
                            .flex_col()
                            .flex_1()
                            .bg(white_milk())
                            .min_h_full()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .justify_between()
                                    .max_w(px(100.))
                                    .flex_1()
                                    .child(
                                        div()
                                            .w(px(90.))
                                            .flex()
                                            .relative()
                                            .flex_col()
                                            .items_center()
                                            .gap_4()
                                            .flex_1()
                                            .flex_shrink_0()
                                            .child(
                                                div()
                                                    .flex_shrink_0()
                                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                        cx.stop_propagation()
                                                    })
                                                    .on_mouse_move(|_, _, cx| cx.stop_propagation())
                                                    .child(
                                                        TitleBar::new()
                                                            .border_0()
                                                            .bg(gpui::transparent_black()),
                                                    ),
                                            )
                                            .children(top_items.into_iter().enumerate().map(
                                                |(ix, (label, icon))| {
                                                    let active = self.active == ix;
                                                    let icon_color = if active {
                                                        gpui::black()
                                                    } else {
                                                        gpui::hsla(0., 0., 0.35, 1.)
                                                    };

                                                    div()
                                                        .id(label)
                                                        .rounded_full()
                                                        .when(active, |s| s.bg(white_milk_dark()))
                                                        .when(!active, |s| {
                                                            s.hover(|h| h.bg(white_milk_hover()))
                                                        })
                                                        .tooltip(move |window, cx| {
                                                            Tooltip::new(label).build(window, cx)
                                                        })
                                                        .tooltip_show_delay(Duration::from_millis(
                                                            300,
                                                        ))
                                                        .child(
                                                            Button::new(label)
                                                                .ghost()
                                                                .size_12()
                                                                .rounded_full()
                                                                .child(
                                                                    Icon::new(icon)
                                                                        .size_full()
                                                                        .text_color(icon_color),
                                                                )
                                                                .on_click(cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        this.active = ix;
                                                                        cx.notify();
                                                                    },
                                                                )),
                                                        )
                                                },
                                            )),
                                    )
                                    .child(
                                        div()
                                            .w(px(90.))
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap_2()
                                            .pb_4()
                                            .children(bottom_items.into_iter().map(
                                                |(label, icon)| {
                                                    div()
                                                        .id(label)
                                                        .rounded_full()
                                                        .when(label == "Profile", |s| {
                                                            s.bg(gpui::white())
                                                        })
                                                        .hover(|h| h.bg(white_milk_hover()))
                                                        .tooltip(move |window, cx| {
                                                            Tooltip::new(label).build(window, cx)
                                                        })
                                                        .tooltip_show_delay(Duration::from_millis(
                                                            300,
                                                        ))
                                                        .child(
                                                            Button::new(label)
                                                                .ghost()
                                                                .size_12()
                                                                .rounded_full()
                                                                .child(
                                                                    Icon::new(icon)
                                                                        .size_full()
                                                                        .text_color(gpui::hsla(
                                                                            0., 0., 0.35, 1.,
                                                                        )),
                                                                )
                                                                .on_click(cx.listener(
                                                                    move |_this, _, _, _cx| {
                                                                        // Handle bottom navigation
                                                                    },
                                                                )),
                                                        )
                                                },
                                            )),
                                    ),
                            ),
                    )
                    // Content
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(DashboardContent::new(
                                "Dashboard",
                                "Welcome to your application.",
                            )),
                    ),
            )
    }
}
