use gpui::{
    div, px, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};

use crate::theme::resolve_theme;
use crate::{StoneLightTheme, FONT_SIZE_XS, FONT_WEIGHT_MEDIUM, RADIUS_SM, SPACE_4, SPACE_8};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Success,
    Warn,
    Danger,
    Neutral,
    Gold,
}

#[derive(IntoElement)]
pub struct StatusBadge {
    label: SharedString,
    tone: BadgeTone,
    theme: Option<StoneLightTheme>,
}

impl StatusBadge {
    pub fn new(tone: BadgeTone, label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            tone,
            theme: None,
        }
    }

    pub fn success(label: impl Into<SharedString>) -> Self {
        Self::new(BadgeTone::Success, label)
    }

    pub fn warn(label: impl Into<SharedString>) -> Self {
        Self::new(BadgeTone::Warn, label)
    }

    pub fn danger(label: impl Into<SharedString>) -> Self {
        Self::new(BadgeTone::Danger, label)
    }

    pub fn neutral(label: impl Into<SharedString>) -> Self {
        Self::new(BadgeTone::Neutral, label)
    }

    pub fn gold(label: impl Into<SharedString>) -> Self {
        Self::new(BadgeTone::Gold, label)
    }

    pub fn theme(mut self, theme: StoneLightTheme) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl RenderOnce for StatusBadge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme, cx);
        let (bg, fg, border) = match self.tone {
            BadgeTone::Success => (
                theme.status_success_bg,
                theme.status_success_text,
                theme.status_success_bg,
            ),
            BadgeTone::Warn => (
                theme.status_warn_bg,
                theme.status_warn_text,
                theme.status_warn_bg,
            ),
            BadgeTone::Danger => (
                theme.status_danger_bg,
                theme.status_danger_text,
                theme.status_danger_bg,
            ),
            BadgeTone::Neutral => (theme.bg_subtle, theme.text_secondary, theme.border_default),
            BadgeTone::Gold => (theme.bg_elevated, theme.accent_gold, theme.accent_gold),
        };

        div()
            .flex()
            .items_center()
            .px(px(SPACE_8))
            .py(px(SPACE_4))
            .rounded(px(RADIUS_SM))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_size(px(FONT_SIZE_XS))
            .font_weight(FontWeight(FONT_WEIGHT_MEDIUM))
            .child(self.label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_constructors() {
        assert_eq!(StatusBadge::success("開").tone, BadgeTone::Success);
        assert_eq!(StatusBadge::warn("暮").tone, BadgeTone::Warn);
        assert_eq!(StatusBadge::danger("閉").tone, BadgeTone::Danger);
        assert_eq!(StatusBadge::neutral("石").tone, BadgeTone::Neutral);
        assert_eq!(StatusBadge::gold("燈").tone, BadgeTone::Gold);
        assert_eq!(StatusBadge::gold("燈").label.as_ref(), "燈");
    }
}
