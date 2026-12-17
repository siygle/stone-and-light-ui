# AGENTS.md

Stone & Light UI（永康光石）is a token-driven design system. React and GPUI must stay visually 1:1.

## Read first

- `tokens/tokens.json` is the only place colors, radius, spacing, type, and motifs are authored.
- `tokens/generate.mjs` writes `packages/react/src/tokens.css`, `packages/react/src/tokens.ts`, and `crates/stone-light-gpui/src/theme_gen.rs`.
- Do not edit those three generated files. Change the JSON, then run codegen.

```bash
node tokens/generate.mjs
node tokens/generate.mjs --check
```

## Rules

- Never hardcode hex, `rgb`, or `rgba` in component styles. React uses `--sl-*` from `tokens.css`. GPUI uses `StoneLightTheme` fields (`Hsla`) and the generated `RADIUS_*`, `SPACE_*`, `FONT_*`, `MOTIF_*` constants.
- Daylight primary is teal glass `#0F5C73` (`accent.primary`). Nocturne primary is amber wall-wash `#E09537`. They are different themes, not an inversion.
- Elevation is a 1px border plus the surface ladder (`canvas` / `subtle` / `surface` / `elevated`). Do not add heavy blurred drop shadows. The only glow is `focusGlow` as a 3px spread ring (`--sl-focus-ring` / `MOTIF_FOCUS_RING`).
- Active list rows use a 7px square step-light (`--sl-step-light` / `MOTIF_STEP_LIGHT`) filled with `accent.gold`.
- Arch cards use `radius.archTop` (`12px 12px 4px 4px`) and exactly `motifs.crenellationSegments` (6) merlons.
- Keep the React semantic API and the GPUI builders aligned: `SanctuaryButton` variants `primary | secondary | spire | ghost` and sizes `sm | md | lg`, `SanctuaryCard` `.archAccent` / `.arch_accent()`, `StatusBadge` tones `success | warn | danger | neutral | gold`, `Segmented` / `Tabs`, `StepLightRow`.

## Where components live

- React: `packages/react/src/components/`, theme context in `packages/react/src/theme.tsx`, component CSS in `packages/react/src/styles.css`.
- GPUI: `crates/stone-light-gpui/src/` (`button.rs`, `card.rs`, `badge.rs`, `segmented.rs`, `step_light.rs`, `theme.rs`). Theme install: `set_theme`, `toggle_theme`, `current_theme`.
- Showcase: `examples/react-showcase/`. GPUI gallery: `crates/stone-light-gpui/examples/gallery.rs`.

## Verify

```bash
npm test
npm run typecheck
npm run build
cargo test
cargo check --examples
```

GPUI 0.3 needs current stable Rust (edition 2024). `rust-toolchain.toml` pins `stable`.
