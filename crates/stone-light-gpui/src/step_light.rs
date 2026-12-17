use gpui::{
    div, prelude::*, px, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};

use crate::style::focus_ring;
use crate::theme::resolve_theme;
use crate::{
    StoneLightTheme, FONT_SIZE_MD, FONT_SIZE_XS, MOTIF_STEP_LIGHT, RADIUS_MD, SPACE_12, SPACE_8,
};

#[derive(IntoElement)]
pub struct StepLightRow {
    id: ElementId,
    label: SharedString,
    detail: Option<SharedString>,
    selected: bool,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    theme: Option<StoneLightTheme>,
}

impl StepLightRow {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            selected: false,
            on_click: None,
            theme: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    pub fn theme(mut self, theme: StoneLightTheme) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl RenderOnce for StepLightRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme, cx);
        let selected = self.selected;
        let dot_color = if selected {
            theme.accent_gold
        } else {
            theme.bg_subtle
        };
        let dot_border = if selected {
            theme.accent_gold
        } else {
            theme.border_strong
        };

        let mut row = div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_12))
            .px(px(SPACE_12))
            .py(px(SPACE_8))
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(if selected {
                theme.accent_gold
            } else {
                theme.border_default
            })
            .bg(if selected {
                theme.bg_elevated
            } else {
                theme.bg_surface
            })
            .text_color(theme.text_primary)
            .child(
                div()
                    .w(px(MOTIF_STEP_LIGHT))
                    .h(px(MOTIF_STEP_LIGHT))
                    .flex_none()
                    .border_1()
                    .border_color(dot_border)
                    .bg(dot_color),
            )
            .child(div().flex_1().text_size(px(FONT_SIZE_MD)).child(self.label));

        if let Some(detail) = self.detail {
            row = row.child(
                div()
                    .text_size(px(FONT_SIZE_XS))
                    .text_color(theme.text_muted)
                    .child(detail),
            );
        }

        if selected {
            row = row.cursor_pointer();
        } else {
            let hover = theme.bg_subtle;
            row = row.cursor_pointer().hover(move |style| style.bg(hover));
        }

        let focus = theme.focus_glow;
        row = row.focus(move |style| style.shadow(focus_ring(focus)));
        if let Some(handler) = self.on_click {
            row = row.on_click(move |event, window, cx| handler(event, window, cx));
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_row_keeps_its_label() {
        let row = StepLightRow::new("vespers", "晚禱")
            .detail("07")
            .selected(true);
        assert!(row.selected);
        assert_eq!(row.label.as_ref(), "晚禱");
        assert_eq!(row.detail.as_deref(), Some("07"));
    }
}
