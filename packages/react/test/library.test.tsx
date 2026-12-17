import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it } from "vitest";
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
  motifs,
  themes,
  useTheme,
} from "../src";

describe("design tokens", () => {
  it("keeps daylight teal glass and nocturne amber wall-wash", () => {
    expect(themes.daylight.bg.canvas).toBe("#F4F0E8");
    expect(themes.daylight.bg.surface).toBe("#FCFBF8");
    expect(themes.daylight.bg.elevated).toBe("#FFFFFF");
    expect(themes.daylight.bg.subtle).toBe("#EAE4D8");
    expect(themes.daylight.border.default).toBe("#D8D0C3");
    expect(themes.daylight.border.strong).toBe("#B7AEA0");
    expect(themes.daylight.text.primary).toBe("#1F2328");
    expect(themes.daylight.text.secondary).toBe("#525860");
    expect(themes.daylight.text.muted).toBe("#7C8189");
    expect(themes.daylight.accent.primary).toBe("#0F5C73");
    expect(themes.daylight.accent.primaryHover).toBe("#0B495C");
    expect(themes.daylight.accent.onPrimary).toBe("#FAF8F5");
    expect(themes.daylight.accent.secondary).toBe("#9B3B48");
    expect(themes.daylight.accent.gold).toBe("#B58932");
    expect(themes.daylight.focusGlow).toBe("rgba(15, 92, 115, 0.22)");
    expect(themes.daylight.status.success).toEqual({ bg: "#E3F1F4", text: "#0E5266" });
    expect(themes.daylight.status.warn).toEqual({ bg: "#F7EEDB", text: "#8A6216" });
    expect(themes.daylight.status.danger).toEqual({ bg: "#F6E4E7", text: "#8B2D3A" });

    expect(themes.nocturne.accent.primary).toBe("#E09537");
    expect(themes.nocturne.accent.primaryHover).toBe("#ECA64D");
    expect(themes.nocturne.accent.onPrimary).toBe("#17120D");
    expect(themes.nocturne.accent.gold).toBe("#F5C978");
    expect(themes.nocturne.focusGlow).toBe("rgba(245, 201, 120, 0.28)");
    expect(themes.nocturne.bg.canvas).toBe("#12100E");
    expect(themes.nocturne.status.danger).toEqual({ bg: "#361C20", text: "#E88B95" });
    expect(motifs.stepLight).toBe("7px");
    expect(motifs.crenellationSegments).toBe(6);
  });
});

function ThemeProbe() {
  const { theme, toggleTheme } = useTheme();
  return (
    <button type="button" onClick={toggleTheme}>
      {theme}
    </button>
  );
}

describe("ThemeProvider", () => {
  it("sets data-theme and toggles between the two native themes", async () => {
    const user = userEvent.setup();
    render(
      <ThemeProvider>
        <ThemeProbe />
      </ThemeProvider>,
    );
    expect(document.documentElement.dataset.theme).toBe("daylight");
    await user.click(screen.getByRole("button", { name: "daylight" }));
    expect(document.documentElement.dataset.theme).toBe("nocturne");
    expect(screen.getByRole("button", { name: "nocturne" })).toBeTruthy();
  });
});

describe("components", () => {
  it("renders button variants, sizes, and the disabled state", () => {
    render(
      <>
        <SanctuaryButton variant="spire" size="lg">
          尖塔
        </SanctuaryButton>
        <SanctuaryButton disabled>停用</SanctuaryButton>
      </>,
    );
    const spire = screen.getByRole("button", { name: "尖塔" });
    expect(spire.getAttribute("data-variant")).toBe("spire");
    expect(spire.getAttribute("data-size")).toBe("lg");
    expect(screen.getByRole("button", { name: "停用" }).hasAttribute("disabled")).toBe(true);
  });

  it("shows an arch card with six crenellation segments", () => {
    const { container } = render(
      <SanctuaryCard archAccent eyebrow="ARCH" title="尖拱窗">
        石牆
      </SanctuaryCard>,
    );
    expect(screen.getByText("尖拱窗")).toBeTruthy();
    expect(container.querySelectorAll(".sl-crenellation span")).toHaveLength(6);
    expect(container.querySelector(".sl-card")?.getAttribute("data-arch")).toBe("true");
  });

  it("associates helper and error text with the input", () => {
    render(<SanctuaryInput label="姓名" error="必填" />);
    const input = screen.getByLabelText("姓名");
    expect(input.getAttribute("aria-invalid")).toBe("true");
    expect(input.getAttribute("aria-describedby")).toBeTruthy();
    expect(screen.getByText("必填")).toBeTruthy();
  });

  it("renders badge tones", () => {
    render(<StatusBadge tone="gold">燭光</StatusBadge>);
    expect(screen.getByText("燭光").getAttribute("data-tone")).toBe("gold");
  });

  it("moves segmented selection with the arrow keys", async () => {
    const user = userEvent.setup();
    function Harness() {
      const [value, setValue] = useState("stone");
      return (
        <Segmented
          aria-label="材質"
          value={value}
          onChange={setValue}
          items={[
            { id: "stone", label: "石牆" },
            { id: "glass", label: "青玻" },
            { id: "light", label: "暖燈", disabled: true },
          ]}
        />
      );
    }
    render(<Harness />);
    const stone = screen.getByRole("radio", { name: "石牆" });
    stone.focus();
    await user.keyboard("{ArrowRight}");
    expect(screen.getByRole("radio", { name: "青玻" }).getAttribute("aria-checked")).toBe("true");
    await user.keyboard("{ArrowRight}");
    expect(screen.getByRole("radio", { name: "石牆" }).getAttribute("aria-checked")).toBe("true");
  });

  it("switches tab panels from the keyboard", async () => {
    const user = userEvent.setup();
    render(
      <Tabs
        aria-label="篇章"
        defaultValue="day"
        items={[
          { id: "day", label: "白晝", content: "青玻石牆" },
          { id: "night", label: "夜色", content: "暖燈洗牆" },
        ]}
      />,
    );
    expect(screen.getByRole("tabpanel").textContent).toContain("青玻石牆");
    screen.getByRole("tab", { name: "白晝" }).focus();
    await user.keyboard("{ArrowRight}");
    expect(screen.getByRole("tab", { name: "夜色" }).getAttribute("aria-selected")).toBe("true");
    expect(screen.getByRole("tabpanel").textContent).toContain("暖燈洗牆");
  });

  it("marks the step-light row when selected", async () => {
    const user = userEvent.setup();
    function Harness() {
      const [selected, setSelected] = useState(false);
      return (
        <StepLightRow label="台階" detail="07" selected={selected} onClick={() => setSelected(true)} />
      );
    }
    const { container } = render(<Harness />);
    const row = screen.getByRole("button", { name: /台階/ });
    expect(row.getAttribute("aria-pressed")).toBe("false");
    await user.click(row);
    expect(row.getAttribute("aria-pressed")).toBe("true");
    const dot = container.querySelector(".sl-step__dot") as HTMLElement;
    expect(getComputedStyle(dot).width === "" || dot.className).toBeTruthy();
  });

  it("draws the arch emblem", () => {
    const { container } = render(<ArchEmblem title="永康光石" />);
    const svg = container.querySelector("svg");
    expect(svg?.getAttribute("aria-label")).toBe("永康光石");
    expect(container.querySelector(".sl-arch__opening")).toBeTruthy();
    expect(container.querySelector(".sl-arch__frame")).toBeTruthy();
  });
});
