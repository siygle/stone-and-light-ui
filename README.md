# Stone & Light UI（永康光石）

跨平台設計系統。同一份 `tokens/tokens.json` 產生 **React（TypeScript + CSS）** 與 **GPUI（Rust）** 的主題，讓白晝與夜色在網頁和原生介面上保持 1:1。

**線上互動預覽：** [https://siygle.github.io/stone-and-light-ui/](https://siygle.github.io/stone-and-light-ui/)

視覺來自真耶穌教會永康教會的日間與夜間建築：尖拱窗框、灰色文化石牆、垂直的青藍色反射玻璃塔、酒紅尖塔屋面與雉堞女兒牆；入夜後是琥珀色洗牆壁燈，以及嵌入花崗石台階的方形踏階燈。

## 視覺原則

兩套主題是各自的材料，不是把色相反轉。

| | Daylight 白晝・青玻石牆 | Nocturne 夜色・暖燈洗牆 |
| --- | --- | --- |
| 主色 `accent.primary` | 青玻 `#0F5C73` | 琥珀洗牆 `#E09537` |
| 主色懸停 | `#0B495C`（更深） | `#ECA64D`（更亮） |
| 主色上的文字 | `#FAF8F5` | `#17120D` |
| 尖塔 `accent.secondary` | 酒紅 `#9B3B48` | `#C95B67` |
| 焦點 / 踏階金 `accent.gold` | `#B58932` | 燭光 `#F5C978` |
| 表面 | 暖石灰岩 | 暗玄武岩 |

幾何（兩邊共用）：

- Radius：`sm 3px`、`md 6px`、`lg 10px`、`archTop 12px 12px 4px 4px`
- Spacing（4px 基準）：`0, 4, 8, 12, 16, 24, 32, 48`
- 層次：`1px` 結構線 + 表面明度階（`canvas` / `subtle` / `surface` / `elevated`）。不要用大模糊投影，否則 GPUI 與 CSS 無法對齊。焦點只做 `3px` 的 `focusGlow` 擴展環。
- 圖案少用：`ArchEmblem` 尖拱標誌、拱形卡片頂部 6 段雉堞、列表選取時的 `7px` 方形踏階燈。

## 專案結構

```text
tokens/tokens.json                         唯一色票與幾何來源
tokens/generate.mjs                        產生 / --check
packages/react/                            @stone-and-light/react
examples/react-showcase/                   Vite 白晝 / 夜色預覽
crates/stone-light-gpui/                   GPUI crate
crates/stone-light-gpui/examples/gallery.rs
```

產生出來、不要手改的檔案：

- `packages/react/src/tokens.css`
- `packages/react/src/tokens.ts`
- `crates/stone-light-gpui/src/theme_gen.rs`

## AI Coding Agent 快速套用指南 (Quick Adoption Guide for AI Coding Agents)

這一節給 Claude Code、Cursor、Codex、Grok Bot 直接貼上。代理要改的是元件用法與 `tokens.json`，不是散落的色碼。

### Prompt Templates

通用：把 Stone & Light 套進現有介面。

```text
Adopt Stone & Light UI (永康光石) from this repository. It is one design-token source for React and GPUI.

Read tokens/tokens.json, packages/react/src/tokens.css, packages/react/src/styles.css, and crates/stone-light-gpui/src/theme_gen.rs before writing UI.

Rules:
- Never hardcode hex, rgb, or rgba. In React use var(--sl-*). In GPUI use StoneLightTheme fields and the generated RADIUS_*, SPACE_*, FONT_*, MOTIF_* constants.
- Two native themes, not an inversion. Daylight（白晝・青玻石牆）primary is teal glass #0F5C73. Nocturne（夜色・暖燈洗牆）primary is amber wall-wash #E09537. Gold is the focus and step-light accent.
- Elevation is a 1px border plus the surface ladder (canvas, subtle, surface, elevated). Do not add heavy blurred drop shadows. Focus is only the 3px focusGlow spread ring.
- Use the existing components instead of restyling raw buttons: SanctuaryButton (primary | secondary | spire | ghost, sm | md | lg), SanctuaryCard with arch accent crenellation, SanctuaryInput, StatusBadge (success | warn | danger | neutral | gold), Segmented / Tabs, ArchEmblem, StepLightRow (7px square gold dot when selected).
- If a color is missing, add it to tokens/tokens.json, run `node tokens/generate.mjs`, then `node tokens/generate.mjs --check`. Do not patch generated files.
```

React 專案：

```text
Add Stone & Light UI to this React app.

1. Depend on @stone-and-light/react (workspace package, or the files under packages/react).
2. Import the stylesheet once: `import "@stone-and-light/react/styles.css"`.
3. Wrap the tree in <ThemeProvider defaultTheme="daylight">. It sets document.documentElement.dataset.theme to "daylight" or "nocturne". Read it with useTheme().
4. Build the screen from SanctuaryButton, SanctuaryCard, SanctuaryInput, StatusBadge, Segmented, Tabs, ArchEmblem, and StepLightRow.
5. New CSS may only reference --sl-* custom properties from packages/react/src/tokens.css. No raw hex.
6. Daylight primary is teal (--sl-accent-primary). Nocturne primary is amber. Do not invert the daylight palette to fake night mode.
7. Keep borders at var(--sl-border-width) (1px). Focus rings use var(--sl-focus-ring) and var(--sl-focus-glow) only.
8. archAccent cards must keep the 6-segment crenellation and border-radius: var(--sl-radius-arch-top).
```

GPUI（Rust）專案：

```text
Add Stone & Light UI to this GPUI app using the stone-light-gpui crate.

1. Depend on gpui 0.3 and stone-light-gpui. The library crate does not open a window. The app binary depends on gpui_platform and calls gpui_platform::application().
2. Before the first frame, call stone_light_gpui::set_theme(cx, ThemeMode::Daylight) or ThemeMode::Nocturne. Toggle with toggle_theme(cx). Read the global with current_theme(cx).
3. StoneLightTheme implements gpui::Global. Every color field is Hsla generated from tokens/tokens.json. Do not call rgb() / hsla() with literals in feature UI.
4. Compose SanctuaryButton::primary/secondary/spire/ghost, SanctuaryCard::new().arch_accent(), StatusBadge::success/warn/danger/neutral/gold, Segmented::new, and StepLightRow::new. Chain .size(), .disabled(), .selected(), .theme(StoneLightTheme), and .on_click / .on_change.
5. Pass .theme(StoneLightTheme::daylight()) or ::nocturne() only when one window must show both themes at once. Otherwise leave it empty so the component uses the global.
6. Spacing and radii come from SPACE_* and RADIUS_* . The step-light dot is MOTIF_STEP_LIGHT (7px). The focus ring is MOTIF_FOCUS_RING (3px) via a zero-blur spread shadow. No large blur shadows.
7. Rust stable is required (GPUI 0.3 uses edition 2024). On Linux enable gpui_platform features wayland and/or x11.
```

### Key File Map

| 代理要看的檔案 | 用途 |
| --- | --- |
| `tokens/tokens.json` | 改顏色、圓角、間距、字級、雉堞段數、踏階燈尺寸的唯一入口 |
| `tokens/generate.mjs` | 產生 CSS / TS / Rust，`--check` 確認沒有漂移 |
| `packages/react/src/tokens.css` | `:root`、`:root[data-theme="daylight"]`、`:root[data-theme="nocturne"]` 的 `--sl-*` |
| `packages/react/src/tokens.ts` | `themes`、`radius`、`spacing`、`typography`、`motifs`、`cssVars` |
| `packages/react/src/styles.css` | 元件樣式，只引用 `--sl-*` |
| `packages/react/src/theme.tsx` | `ThemeProvider`、`useTheme` |
| `packages/react/src/components/` | React 元件 |
| `crates/stone-light-gpui/src/theme_gen.rs` | `ThemeMode`、`StoneLightTheme`、`daylight()` / `nocturne()`、`impl Global` |
| `crates/stone-light-gpui/src/theme.rs` | `set_theme`、`toggle_theme`、`current_theme` |
| `crates/stone-light-gpui/src/` | `button.rs`、`card.rs`、`badge.rs`、`segmented.rs`、`step_light.rs` |
| `examples/react-showcase/` | 互動預覽 |
| `crates/stone-light-gpui/examples/gallery.rs` | 同一個視窗裡並排白晝、夜色與即時主題 |
| `AGENTS.md` | 在這個 repo 裡工作時的短規則 |

### Strict Rules & Visual Principles for Agents

1. 不要在元件、showcase 或 gallery 裡寫死 hex。React 用 `var(--sl-…)`；GPUI 用 `theme.accent_primary` 這類欄位。色票展示若要畫對照色塊，讀 `themes` / `StoneLightTheme`，不要複製一份色碼。
2. 白晝主色是青玻，夜色主色是琥珀。夜色不是白晝的反相；`bg.subtle` 在白晝比 canvas 更深，在夜色比 elevated 更亮。
3. 層次只用 `1px` 邊線與表面明度。`box-shadow` 僅允許 `0 0 0 var(--sl-focus-ring) var(--sl-focus-glow)`。GPUI 對應 `BoxShadow` 的 blur 為 0、spread 為 `MOTIF_FOCUS_RING`。
4. 選取列用方形踏階燈，不用圓點、不用勾選圖示代替那顆 7px 方塊。
5. 改 token 的流程固定為：編輯 `tokens/tokens.json` → `node tokens/generate.mjs` → `node tokens/generate.mjs --check` → 再跑 React 與 `cargo test`。`--check` 失敗代表產生檔與 JSON 不一致，不要手改產生檔來消掉它。
6. 新增元件時，React 與 GPUI 使用同一組語意名稱與狀態（variant、size、tone、arch accent、selected）。

### Quick Integration Steps

#### React

```bash
npm install
npm run build
npm run showcase
```

```tsx
import "@stone-and-light/react/styles.css";
import {
  SanctuaryButton,
  SanctuaryCard,
  ThemeProvider,
  useTheme,
} from "@stone-and-light/react";

function Toolbar() {
  const { theme, toggleTheme } = useTheme();
  return (
    <SanctuaryButton variant="secondary" onClick={toggleTheme}>
      {theme === "daylight" ? "夜色" : "白晝"}
    </SanctuaryButton>
  );
}

export function App() {
  return (
    <ThemeProvider defaultTheme="daylight">
      <SanctuaryCard archAccent eyebrow="Yongkang" title="青玻石牆">
        <Toolbar />
        <SanctuaryButton>進入</SanctuaryButton>
      </SanctuaryCard>
    </ThemeProvider>
  );
}
```

`ThemeProvider` 會把 `data-theme` 寫到 `<html>`。`:root` 與 `:root[data-theme="daylight"]` 共用白晝變數；`:root[data-theme="nocturne"]` 覆寫顏色，圓角與間距仍繼承。

#### GPUI

Crate 只依賴 `gpui`。開啟視窗的 binary 再依賴 `gpui_platform`（Linux 打開 `wayland` 與／或 `x11`）。需要目前的 stable Rust。

```rust
use gpui::{prelude::*, App, Context, Render, Window};
use gpui_platform::application;
use stone_light_gpui::{
    set_theme, toggle_theme, ButtonSize, SanctuaryButton, SanctuaryCard, ThemeMode,
};

struct Root;

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        SanctuaryCard::new().arch_accent().title("青玻石牆").child(
            SanctuaryButton::primary("enter", "進入")
                .size(ButtonSize::Md)
                .on_click(cx.listener(|_this, _event, _window, cx| {
                    toggle_theme(cx);
                    cx.notify();
                })),
        )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        set_theme(cx, ThemeMode::Daylight);
        // cx.open_window(..., |_, cx| cx.new(|_| Root))
    });
}
```

`Context<T>` 可以 deref 成 `App`，所以 `set_theme` / `toggle_theme` 在 listener 裡直接收到 `cx`。元件省略 `.theme(...)` 時讀取 global；gallery 會把 `StoneLightTheme::daylight()` 與 `::nocturne()` 傳進去，讓同一個視窗同時畫出兩套材料。

## Design tokens

顏色的完整清單在 `tokens/tokens.json` 的 `themes.daylight` 與 `themes.nocturne`。CSS 變數把路徑攤成 `--sl-bg-canvas`、`--sl-accent-primary-hover`、`--sl-status-danger-text`、`--sl-focus-glow`。Rust 欄位是 `bg_canvas`、`accent_primary_hover`、`status_danger_text`、`focus_glow`。

其他群組：

- `radius` → `--sl-radius-sm|md|lg|arch-top`，Rust 為 `RADIUS_SM`、`RADIUS_MD`、`RADIUS_LG`、`RADIUS_ARCH_TL/TR/BR/BL`
- `spacing` → `--sl-space-0` … `--sl-space-48`，Rust 為 `SPACE_0` … `SPACE_48`
- `typography` → `--sl-font-sans`、`--sl-font-serif`、`--sl-font-size-*`、`--sl-font-weight-*`
- `motifs` → 踏階燈 `7px`、雉堞 `6` 段、焦點環 `3px`、邊線 `1px`

字體後備包含 Source Sans 3 / Source Serif 4 與 Noto Sans TC / Noto Serif TC，沒有載入網頁字型時仍落在系統無襯線與襯線。

## React API

套件名稱 `@stone-and-light/react`。樣式入口是 `@stone-and-light/react/styles.css`（已帶入 `tokens.css`）。

| 元件 | 要點 |
| --- | --- |
| `ThemeProvider` / `useTheme` | `theme`、`setTheme`、`toggleTheme`；受控時傳入 `theme` |
| `SanctuaryButton` | `variant`: `primary` `secondary` `spire` `ghost`；`size`: `sm` `md` `lg`；`disabled` |
| `SanctuaryCard` | `title`、`eyebrow`、`archAccent`（6 段雉堞 + archTop 圓角） |
| `SanctuaryInput` | `label`、`helperText`、`error`（`aria-invalid` 與描述文字） |
| `StatusBadge` | `tone`: `success` `warn` `danger` `neutral` `gold` |
| `Segmented` | `role="radiogroup"`，方向鍵、Home、End，略過 `disabled` |
| `Tabs` | `role="tablist"` / `tab` / `tabpanel`，同一套鍵盤行為 |
| `ArchEmblem` | 尖拱 SVG，開口填 `--sl-accent-primary` |
| `StepLightRow` | `aria-pressed`；選取時 7px 方塊填 `--sl-accent-gold` |

## GPUI API

`StoneLightTheme` 由 `daylight()`、`nocturne()`、`for_mode(ThemeMode)` 建構，並 `impl Global for StoneLightTheme`。

| 型別 | 建構 |
| --- | --- |
| `SanctuaryButton` | `::primary` `::secondary` `::spire` `::ghost`，再 `.size(ButtonSize)` `.disabled()` `.on_click()` `.theme()` |
| `SanctuaryCard` | `::new().title().eyebrow().arch_accent().child().theme()` |
| `StatusBadge` | `::success` `::warn` `::danger` `::neutral` `::gold` |
| `Segmented` | `::new(id, items, selected_id).on_change().theme()`；方向鍵會略過 disabled |
| `StepLightRow` | `::new(id, label).detail().selected().on_click().theme()` |

`cargo run --example gallery` 需要圖形 session，以及 gpui_platform 的 Wayland 或 X11 feature。沒有 display 時仍應能 `cargo check --examples`。

## 開發與驗證

```bash
node tokens/generate.mjs --check
npm install
npm test
npm run typecheck
npm run build
npm run showcase:build
cargo test
cargo check --examples
```

Linux 編譯 GPUI 需要 pkg-config、Fontconfig、Wayland、XKBCommon、XCB 與 Vulkan loader。GPUI 不保證 MSRV，請用 `rustup default stable`（本 repo 的 `rust-toolchain.toml` 已指定 `stable`）。

變更 token 之後，`--check` 必須是零漂移。`cargo test` 會把每個 `Hsla` 轉回 sRGB，對照 `tokens.json` 裡的 hex 與 alpha。
