use gpui_kit::{base::StyledExt, *};

#[derive(IntoElement)]
pub struct DashboardContent {
    title: SharedString,
    description: SharedString,
}

impl DashboardContent {
    pub fn new(title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
        }
    }
}

impl RenderOnce for DashboardContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_6()
            .child(div().font_bold().text_2xl().child(self.title))
            .child(div().text_color(rgb(0x888888)).child(self.description))
    }
}
