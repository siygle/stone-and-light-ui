use gpui::{
    div, prelude::*, px, size, App, Bounds, Context, ParentElement, Render, SharedString, Styled,
    Window, WindowBounds, WindowOptions,
};
use gpui_platform::application;
use stone_light_gpui::{
    current_theme, set_theme, toggle_theme, BadgeTone, ButtonSize, SanctuaryButton, SanctuaryCard,
    SegmentItem, Segmented, StatusBadge, StepLightRow, StoneLightTheme, ThemeMode,
};

struct Gallery {
    segment: SharedString,
    row: SharedString,
}

impl Gallery {
    fn new() -> Self {
        Self {
            segment: "stone".into(),
            row: "glass".into(),
        }
    }
}

fn column(theme: StoneLightTheme, name: &str, title: &str) -> impl IntoElement {
    let prefix = name.to_string();
    div()
        .flex()
        .flex_col()
        .flex_1()
        .h_full()
        .bg(theme.bg_canvas)
        .text_color(theme.text_primary)
        .p(px(stone_light_gpui::SPACE_16))
        .gap(px(stone_light_gpui::SPACE_12))
        .border_r_1()
        .border_color(theme.border_default)
        .child(
            div()
                .text_size(px(stone_light_gpui::FONT_SIZE_LG))
                .child(title.to_string()),
        )
        .child(
            SanctuaryCard::new()
                .theme(theme)
                .arch_accent()
                .eyebrow("ARCH")
                .title("尖拱")
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(stone_light_gpui::SPACE_8))
                        .child(
                            SanctuaryButton::primary(
                                SharedString::from(format!("{prefix}-p")),
                                "主要",
                            )
                            .size(ButtonSize::Sm)
                            .theme(theme),
                        )
                        .child(
                            SanctuaryButton::secondary(
                                SharedString::from(format!("{prefix}-s")),
                                "石牆",
                            )
                            .theme(theme),
                        )
                        .child(
                            SanctuaryButton::spire(
                                SharedString::from(format!("{prefix}-sp")),
                                "尖塔",
                            )
                            .size(ButtonSize::Lg)
                            .theme(theme),
                        )
                        .child(
                            SanctuaryButton::ghost(
                                SharedString::from(format!("{prefix}-g")),
                                "幽靈",
                            )
                            .theme(theme),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .gap(px(stone_light_gpui::SPACE_8))
                .child(StatusBadge::success("開啓").theme(theme))
                .child(StatusBadge::warn("薄暮").theme(theme))
                .child(StatusBadge::danger("封閉").theme(theme))
                .child(StatusBadge::neutral("石材").theme(theme))
                .child(StatusBadge::gold("踏階燈").theme(theme)),
        )
        .child(
            Segmented::new(
                SharedString::from(format!("{prefix}-seg")),
                vec![
                    SegmentItem::new("stone", "石牆"),
                    SegmentItem::new("glass", "青玻"),
                    SegmentItem::new("light", "暖燈"),
                ],
                "glass",
            )
            .theme(theme),
        )
        .child(
            StepLightRow::new(SharedString::from(format!("{prefix}-row")), "青玻高塔")
                .detail("03")
                .selected(true)
                .theme(theme),
        )
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let live = *current_theme(cx);
        let segment = self.segment.clone();
        let row = self.row.clone();
        let label = if live.mode == ThemeMode::Daylight {
            "切換夜色"
        } else {
            "切換白晝"
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(live.bg_canvas)
            .text_color(live.text_primary)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(stone_light_gpui::SPACE_16))
                    .py(px(stone_light_gpui::SPACE_12))
                    .bg(live.bg_surface)
                    .border_b_1()
                    .border_color(live.border_default)
                    .child("Stone & Light · 永康光石")
                    .child(
                        SanctuaryButton::secondary("toggle-theme", label)
                            .theme(live)
                            .on_click(cx.listener(|_this, _event, _window, cx| {
                                toggle_theme(cx);
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .overflow_hidden()
                    .child(column(StoneLightTheme::daylight(), "day", "白晝・青玻石牆"))
                    .child(column(
                        StoneLightTheme::nocturne(),
                        "night",
                        "夜色・暖燈洗牆",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .h_full()
                            .gap(px(stone_light_gpui::SPACE_12))
                            .p(px(stone_light_gpui::SPACE_16))
                            .bg(live.bg_canvas)
                            .child("即時主題")
                            .child(
                                Segmented::new(
                                    "live-seg",
                                    vec![
                                        SegmentItem::new("stone", "石牆"),
                                        SegmentItem::new("glass", "青玻"),
                                        SegmentItem::new("light", "暖燈").disabled(true),
                                    ],
                                    segment.clone(),
                                )
                                .theme(live)
                                .on_change(cx.listener(
                                    |this, id: &SharedString, _window, cx| {
                                        this.segment = id.clone();
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                StepLightRow::new("live-narthex", "門廊台階")
                                    .selected(row.as_ref() == "narthex")
                                    .theme(live)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.row = "narthex".into();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                StepLightRow::new("live-glass", "青玻高塔")
                                    .detail("03")
                                    .selected(row.as_ref() == "glass")
                                    .theme(live)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.row = "glass".into();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                StatusBadge::new(
                                    if live.mode == ThemeMode::Daylight {
                                        BadgeTone::Success
                                    } else {
                                        BadgeTone::Gold
                                    },
                                    segment,
                                )
                                .theme(live),
                            ),
                    ),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        set_theme(cx, ThemeMode::Daylight);
        let bounds = Bounds::centered(None, size(px(1180.0), px(760.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(|_cx| Gallery::new()),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
