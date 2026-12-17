use gpui::App;

use crate::{StoneLightTheme, ThemeMode};

/// Install Daylight or Nocturne as the [`StoneLightTheme`] global.
pub fn set_theme(cx: &mut App, mode: ThemeMode) {
    cx.set_global(StoneLightTheme::for_mode(mode));
}

/// Flip between Daylight and Nocturne.
///
/// A missing global is treated as Daylight, so the first toggle installs Nocturne.
pub fn toggle_theme(cx: &mut App) {
    let current = cx
        .try_global::<StoneLightTheme>()
        .map(|theme| theme.mode)
        .unwrap_or(ThemeMode::Daylight);
    let next = match current {
        ThemeMode::Daylight => ThemeMode::Nocturne,
        ThemeMode::Nocturne => ThemeMode::Daylight,
    };
    set_theme(cx, next);
}

/// Borrow the active theme. Panics if [`set_theme`] has not run.
pub fn current_theme(cx: &App) -> &StoneLightTheme {
    cx.try_global::<StoneLightTheme>().unwrap_or_else(|| {
        panic!(
            "StoneLightTheme is not installed. Call stone_light_gpui::set_theme before rendering."
        )
    })
}

pub(crate) fn resolve_theme(theme: Option<StoneLightTheme>, cx: &App) -> StoneLightTheme {
    theme.unwrap_or_else(|| *current_theme(cx))
}
