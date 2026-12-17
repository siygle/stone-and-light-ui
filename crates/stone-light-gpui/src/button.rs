use gpui::{
    div, prelude::*, px, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window,
};

use crate::style::{focus_ring, radius_for, spire_hover};
use crate::theme::resolve_theme;
use crate::{
    StoneLightTheme, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, FONT_WEIGHT_MEDIUM, SPACE_12,
    SPACE_16, SPACE_4, SPACE_8,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Spire,
    Ghost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
}

#[derive(IntoElement)]
pub struct SanctuaryButton {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    theme: Option<StoneLightTheme>,
}

impl SanctuaryButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Primary,
            size: ButtonSize::Md,
            disabled: false,
            on_click: None,
            theme: None,
        }
    }

    pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label)
    }

    pub fn secondary(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Secondary)
    }

    pub fn spire(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Spire)
    }

    pub fn ghost(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Ghost)
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Paint with this palette instead of the [`crate::current_theme`] global.
    pub fn theme(mut self, theme: StoneLightTheme) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl RenderOnce for SanctuaryButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme, cx);
        let (pad_x, pad_y, font_size) = match self.size {
            ButtonSize::Sm => (SPACE_8, SPACE_4, FONT_SIZE_XS),
            ButtonSize::Md => (SPACE_12, SPACE_8, FONT_SIZE_SM),
            ButtonSize::Lg => (SPACE_16, SPACE_12, FONT_SIZE_MD),
        };
        let (bg, fg, border, hover) = match self.variant {
            ButtonVariant::Primary => (
                theme.accent_primary,
                theme.accent_on_primary,
                theme.accent_primary,
                theme.accent_primary_hover,
            ),
            ButtonVariant::Secondary => (
                theme.bg_elevated,
                theme.text_primary,
                theme.border_default,
                theme.bg_subtle,
            ),
            ButtonVariant::Spire => {
                let hover = spire_hover(&theme);
                (
                    theme.accent_secondary,
                    theme.accent_on_primary,
                    theme.accent_secondary,
                    hover,
                )
            }
            ButtonVariant::Ghost => (
                theme.bg_canvas.opacity(0.0),
                theme.text_secondary,
                theme.border_default.opacity(0.0),
                theme.bg_subtle,
            ),
        };

        let mut button = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .px(px(pad_x))
            .py(px(pad_y))
            .rounded(px(radius_for(self.size)))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_size(px(font_size))
            .font_weight(FontWeight(FONT_WEIGHT_MEDIUM))
            .child(self.label);

        if self.disabled {
            button = button.opacity(0.45);
        } else {
            let focus = theme.focus_glow;
            let hover_border = match self.variant {
                ButtonVariant::Ghost => theme.border_default,
                ButtonVariant::Secondary => theme.border_strong,
                _ => hover,
            };
            let hover_text = match self.variant {
                ButtonVariant::Ghost => theme.text_primary,
                _ => fg,
            };
            button = button
                .cursor_pointer()
                .hover(move |style| {
                    style
                        .bg(hover)
                        .border_color(hover_border)
                        .text_color(hover_text)
                })
                .focus(move |style| style.shadow(focus_ring(focus)));
            if let Some(handler) = self.on_click {
                button = button.on_click(move |event, window, cx| handler(event, window, cx));
            }
        }

        button
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builders_keep_variant_size_and_label() {
        let button = SanctuaryButton::spire("enter", "尖塔")
            .size(ButtonSize::Lg)
            .disabled(true);
        assert_eq!(button.variant, ButtonVariant::Spire);
        assert_eq!(button.size, ButtonSize::Lg);
        assert!(button.disabled);
        assert_eq!(button.label.as_ref(), "尖塔");

        assert_eq!(
            SanctuaryButton::secondary("s", "石").variant,
            ButtonVariant::Secondary
        );
        assert_eq!(
            SanctuaryButton::ghost("g", "影").variant,
            ButtonVariant::Ghost
        );
        assert_eq!(
            SanctuaryButton::primary("p", "光").variant,
            ButtonVariant::Primary
        );
    }
}
