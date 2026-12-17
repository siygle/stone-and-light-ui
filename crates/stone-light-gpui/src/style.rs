use gpui::{px, BoxShadow, Hsla, Styled};

use crate::{
    RADIUS_ARCH_BL, RADIUS_ARCH_BR, RADIUS_ARCH_TL, RADIUS_ARCH_TR, RADIUS_LG, RADIUS_MD, RADIUS_SM,
};

pub(crate) fn radius_for(size: crate::ButtonSize) -> f32 {
    match size {
        crate::ButtonSize::Sm => RADIUS_SM,
        crate::ButtonSize::Md => RADIUS_MD,
        crate::ButtonSize::Lg => RADIUS_LG,
    }
}

pub(crate) fn focus_ring(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.0), px(0.0), color).spread_radius(px(crate::MOTIF_FOCUS_RING))]
}

pub(crate) fn arch_top<E: Styled>(element: E) -> E {
    element
        .rounded_tl(px(RADIUS_ARCH_TL))
        .rounded_tr(px(RADIUS_ARCH_TR))
        .rounded_br(px(RADIUS_ARCH_BR))
        .rounded_bl(px(RADIUS_ARCH_BL))
}

/// Darken Daylight burgundy and lighten Nocturne rose without a second hex value.
pub(crate) fn spire_hover(theme: &crate::StoneLightTheme) -> Hsla {
    theme
        .accent_secondary
        .blend(theme.text_primary.opacity(0.18))
}
