use gpui::{
    div, prelude::*, px, AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};

use crate::style::arch_top;
use crate::theme::resolve_theme;
use crate::{
    StoneLightTheme, FONT_SIZE_LG, FONT_SIZE_XS, FONT_WEIGHT_MEDIUM, FONT_WEIGHT_SEMIBOLD,
    MOTIF_CRENELLATION_SEGMENTS, RADIUS_LG, SPACE_12, SPACE_16, SPACE_4, SPACE_8,
};

#[derive(IntoElement)]
pub struct SanctuaryCard {
    title: Option<SharedString>,
    eyebrow: Option<SharedString>,
    arch_accent: bool,
    children: Vec<AnyElement>,
    theme: Option<StoneLightTheme>,
}

impl SanctuaryCard {
    pub fn new() -> Self {
        Self {
            title: None,
            eyebrow: None,
            arch_accent: false,
            children: Vec::new(),
            theme: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn eyebrow(mut self, eyebrow: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(eyebrow.into());
        self
    }

    /// Six-segment crenellation and the arch-top corner radius.
    pub fn arch_accent(mut self) -> Self {
        self.arch_accent = true;
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn theme(mut self, theme: StoneLightTheme) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl Default for SanctuaryCard {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for SanctuaryCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme, cx);
        let arch = self.arch_accent;
        let mut card = div()
            .flex()
            .flex_col()
            .bg(theme.bg_surface)
            .text_color(theme.text_primary)
            .border_1()
            .border_color(theme.border_default)
            .overflow_hidden();
        card = if arch {
            arch_top(card)
        } else {
            card.rounded(px(RADIUS_LG))
        };

        if arch {
            let segments = MOTIF_CRENELLATION_SEGMENTS as usize;
            card = card.child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(SPACE_4))
                    .h(px(6.0))
                    .mt(px(SPACE_8))
                    .mx(px(SPACE_12))
                    .children((0..segments).map(|_| {
                        div()
                            .flex_1()
                            .h(px(6.0))
                            .bg(theme.accent_secondary)
                            .rounded_tl(px(1.0))
                            .rounded_tr(px(1.0))
                    })),
            );
        }

        card = card.when_some(self.eyebrow, |element, eyebrow| {
            element.child(
                div()
                    .px(px(SPACE_16))
                    .pt(px(SPACE_12))
                    .text_size(px(FONT_SIZE_XS))
                    .font_weight(FontWeight(FONT_WEIGHT_MEDIUM))
                    .text_color(theme.text_muted)
                    .child(eyebrow),
            )
        });
        card = card.when_some(self.title, |element, title| {
            element.child(
                div()
                    .px(px(SPACE_16))
                    .pt(px(SPACE_12))
                    .text_size(px(FONT_SIZE_LG))
                    .font_weight(FontWeight(FONT_WEIGHT_SEMIBOLD))
                    .child(title),
            )
        });

        card.child(
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_8))
                .p(px(SPACE_16))
                .children(self.children),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arch_accent_is_opt_in() {
        let plain = SanctuaryCard::new().title("石牆");
        assert!(!plain.arch_accent);
        assert_eq!(plain.title.as_deref(), Some("石牆"));

        let arch = SanctuaryCard::new().arch_accent().eyebrow("ARCH");
        assert!(arch.arch_accent);
        assert_eq!(arch.eyebrow.as_deref(), Some("ARCH"));
    }
}
