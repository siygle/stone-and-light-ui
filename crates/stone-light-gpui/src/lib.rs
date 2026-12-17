//! Stone & Light UI for [GPUI](https://gpui.rs).
//!
//! Colors, radii, and spacing are generated from `tokens/tokens.json`.
//! Call [`set_theme`] before the first frame, then build views with
//! [`SanctuaryButton`], [`SanctuaryCard`], [`StatusBadge`], [`Segmented`],
//! and [`StepLightRow`]. Pass [`SanctuaryButton::theme`] (and the same method
//! on the other components) when one window must show both Daylight and Nocturne.

#[cfg(test)]
mod palette_test;

mod badge;
mod button;
mod card;
mod segmented;
mod step_light;
mod style;
mod theme;
#[allow(clippy::all)]
mod theme_gen;

pub use badge::{BadgeTone, StatusBadge};
pub use button::{ButtonSize, ButtonVariant, SanctuaryButton};
pub use card::SanctuaryCard;
pub use segmented::{SegmentItem, Segmented};
pub use step_light::StepLightRow;
pub use theme::{current_theme, set_theme, toggle_theme};
pub use theme_gen::*;
