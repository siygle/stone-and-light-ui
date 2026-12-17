use std::rc::Rc;

use gpui::{
    div, prelude::*, px, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window,
};

use crate::style::focus_ring;
use crate::theme::resolve_theme;
use crate::{
    StoneLightTheme, FONT_SIZE_SM, FONT_WEIGHT_MEDIUM, RADIUS_MD, RADIUS_SM, SPACE_12, SPACE_4,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentItem {
    pub id: SharedString,
    pub label: SharedString,
    pub disabled: bool,
}

impl SegmentItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(IntoElement)]
pub struct Segmented {
    id: SharedString,
    items: Vec<SegmentItem>,
    selected: SharedString,
    on_change: Option<Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>>,
    theme: Option<StoneLightTheme>,
}

impl Segmented {
    pub fn new(
        id: impl Into<SharedString>,
        items: Vec<SegmentItem>,
        selected: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            selected: selected.into(),
            on_change: None,
            theme: None,
        }
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn theme(mut self, theme: StoneLightTheme) -> Self {
        self.theme = Some(theme);
        self
    }
}

fn step_index(items: &[SegmentItem], current: usize, delta: isize) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let len = items.len() as isize;
    let mut index = current as isize;
    for _ in 0..items.len() {
        index = (index + delta).rem_euclid(len);
        if !items[index as usize].disabled {
            return Some(index as usize);
        }
    }
    None
}

impl RenderOnce for Segmented {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme, cx);
        let items = self.items;
        let selected_index = items
            .iter()
            .position(|item| item.id == self.selected)
            .unwrap_or(0);
        let on_change = self.on_change;
        let group_id = self.id;

        let mut row = div()
            .id(group_id.clone())
            .flex()
            .flex_row()
            .gap(px(SPACE_4))
            .p(px(SPACE_4))
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(theme.border_default)
            .bg(theme.bg_subtle);

        for (index, item) in items.iter().enumerate() {
            let selected = index == selected_index && !item.disabled;
            let item_id: ElementId = SharedString::from(format!("{}-{}", group_id, item.id)).into();
            let callback = on_change.clone();
            let id = item.id.clone();
            let label = item.label.clone();
            let disabled = item.disabled;
            let mut segment = div()
                .id(item_id)
                .px(px(SPACE_12))
                .py(px(SPACE_4))
                .rounded(px(RADIUS_SM))
                .border_1()
                .text_size(px(FONT_SIZE_SM))
                .font_weight(gpui::FontWeight(FONT_WEIGHT_MEDIUM))
                .child(label);

            if selected {
                segment = segment
                    .bg(theme.bg_elevated)
                    .border_color(theme.border_default)
                    .text_color(theme.text_primary);
            } else {
                segment = segment
                    .bg(theme.bg_subtle)
                    .border_color(theme.bg_subtle)
                    .text_color(theme.text_secondary);
            }

            if disabled {
                segment = segment.opacity(0.4);
            } else {
                let focus = theme.focus_glow;
                let hover_bg = theme.bg_elevated;
                let hover_text = theme.text_primary;
                segment = segment
                    .cursor_pointer()
                    .tab_index(index as isize)
                    .focus(move |style| style.shadow(focus_ring(focus)));
                if !selected {
                    segment = segment.hover(move |style| style.bg(hover_bg).text_color(hover_text));
                }
                segment = segment.on_click(move |_event, window, cx| {
                    if let Some(callback) = callback.as_ref() {
                        callback(&id, window, cx);
                    }
                });
            }
            row = row.child(segment);
        }

        let keyboard_items = items;
        let keyboard_change = on_change;
        row.on_key_down(move |event, window, cx| {
            let key = event.keystroke.key.as_str();
            let next = match key {
                "left" | "up" => step_index(&keyboard_items, selected_index, -1),
                "right" | "down" => step_index(&keyboard_items, selected_index, 1),
                "home" => keyboard_items.iter().position(|item| !item.disabled),
                "end" => keyboard_items.iter().rposition(|item| !item.disabled),
                _ => return,
            };
            cx.stop_propagation();
            if let Some(index) = next {
                if index != selected_index {
                    if let Some(callback) = keyboard_change.as_ref() {
                        callback(&keyboard_items[index].id, window, cx);
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_selected_id_and_skips_disabled_segments() {
        let items = vec![
            SegmentItem::new("stone", "石牆"),
            SegmentItem::new("glass", "青玻"),
            SegmentItem::new("light", "暖燈").disabled(true),
        ];
        let segmented = Segmented::new("material", items.clone(), "glass");
        assert_eq!(segmented.selected.as_ref(), "glass");
        assert_eq!(segmented.items.len(), 3);
        assert_eq!(step_index(&items, 1, 1), Some(0));
        assert_eq!(step_index(&items, 0, -1), Some(1));
    }
}
