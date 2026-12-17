import { useState } from "react";
import {
  ArchEmblem,
  SanctuaryButton,
  SanctuaryCard,
  SanctuaryInput,
  Segmented,
  StatusBadge,
  StepLightRow,
  Tabs,
  ThemeProvider,
  themes,
  useTheme,
  type ThemeName,
} from "@stone-and-light/react";

const rows = [
  { id: "narthex", label: "門廊台階", detail: "01" },
  { id: "nave", label: "中殿石牆", detail: "02" },
  { id: "glass", label: "青玻高塔", detail: "03" },
  { id: "spire", label: "尖塔屋簷", detail: "04" },
];

function Swatches() {
  return (
    <div className="swatches">
      {(Object.keys(themes) as ThemeName[]).map((name) => {
        const theme = themes[name];
        const chips = [
          ["canvas", theme.bg.canvas, theme.text.primary],
          ["surface", theme.bg.surface, theme.text.primary],
          ["primary", theme.accent.primary, theme.accent.onPrimary],
          ["spire", theme.accent.secondary, theme.accent.onPrimary],
          ["gold", theme.accent.gold, theme.bg.canvas],
        ] as const;
        return (
          <section key={name} className="swatch-block">
            <h2>{name === "daylight" ? "白晝" : "夜色"}</h2>
            <div className="swatch-grid">
              {chips.map(([label, background, color]) => (
                <div key={label} className="swatch" style={{ background, color }}>
                  <span>{label}</span>
                </div>
              ))}
            </div>
          </section>
        );
      })}
    </div>
  );
}

function Gallery() {
  const { theme, setTheme } = useTheme();
  const [row, setRow] = useState("glass");
  const [name, setName] = useState("永康");
  return (
    <div className="showcase">
      <header className="topbar">
        <div className="brand">
          <ArchEmblem size={40} title="永康光石" />
          <div>
            <h1>Stone &amp; Light</h1>
            <p>永康光石 · {theme === "daylight" ? "白晝・青玻石牆" : "夜色・暖燈洗牆"}</p>
          </div>
        </div>
        <Segmented
          aria-label="主題"
          value={theme}
          onChange={(id) => setTheme(id as ThemeName)}
          items={[
            { id: "daylight", label: "白晝" },
            { id: "nocturne", label: "夜色" },
          ]}
        />
      </header>
      <main className="layout">
        <aside className="stack">
          {rows.map((item) => (
            <StepLightRow
              key={item.id}
              label={item.label}
              detail={item.detail}
              selected={row === item.id}
              onClick={() => setRow(item.id)}
            />
          ))}
        </aside>
        <div className="stage">
          <SanctuaryCard archAccent eyebrow="Pointed arch" title="尖拱與雉堞">
            <p className="note">1px 結構線、表面明度階，以及方形踏階燈。沒有厚重模糊陰影。</p>
            <div className="button-row">
              <SanctuaryButton size="sm">進入</SanctuaryButton>
              <SanctuaryButton>青玻</SanctuaryButton>
              <SanctuaryButton size="lg">長窗</SanctuaryButton>
              <SanctuaryButton variant="secondary">石牆</SanctuaryButton>
              <SanctuaryButton variant="spire">尖塔</SanctuaryButton>
              <SanctuaryButton variant="ghost">夜色</SanctuaryButton>
              <SanctuaryButton disabled>關閉</SanctuaryButton>
            </div>
          </SanctuaryCard>
          <SanctuaryCard eyebrow="Inscription" title="銘刻">
            <SanctuaryInput
              label="名稱"
              value={name}
              placeholder="石與光"
              helperText="焦點環使用 focus glow，不另外寫死色碼。"
              onChange={(event) => setName(event.target.value)}
            />
            <div className="badge-row">
              <StatusBadge tone="success">開啓</StatusBadge>
              <StatusBadge tone="warn">薄暮</StatusBadge>
              <StatusBadge tone="danger">封閉</StatusBadge>
              <StatusBadge tone="neutral">石材</StatusBadge>
              <StatusBadge tone="gold">踏階燈</StatusBadge>
            </div>
          </SanctuaryCard>
          <Tabs
            aria-label="篇章"
            defaultValue="day"
            items={[
              {
                id: "day",
                label: "白晝",
                content: "青玻是主色，石灰岩牆面承托它。酒紅尖塔只作點綴。",
              },
              {
                id: "night",
                label: "夜色",
                content: "琥珀洗牆是主色，玄武岩表面沉下去，燭光金負責焦點與踏階燈。",
              },
              {
                id: "arch",
                label: "尖拱",
                content: "圓角只用 sm 3 / md 6 / lg 10，拱頂卡片才用 12 12 4 4。",
              },
            ]}
          />
        </div>
        <Swatches />
      </main>
    </div>
  );
}

export function App() {
  return (
    <ThemeProvider defaultTheme="daylight">
      <Gallery />
    </ThemeProvider>
  );
}
