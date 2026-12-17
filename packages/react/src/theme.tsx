import {
  createContext,
  useCallback,
  useContext,
  useLayoutEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import type { ThemeName } from "./tokens";

export interface ThemeContextValue {
  theme: ThemeName;
  setTheme: (theme: ThemeName) => void;
  toggleTheme: () => void;
}

const ThemeContext = createContext<ThemeContextValue | null>(null);

export interface ThemeProviderProps {
  theme?: ThemeName;
  defaultTheme?: ThemeName;
  onThemeChange?: (theme: ThemeName) => void;
  children: ReactNode;
}

/**
 * Writes `data-theme="daylight" | "nocturne"` on `<html>` so `tokens.css`
 * custom properties resolve. Pass `theme` for a controlled value.
 */
export function ThemeProvider({
  theme,
  defaultTheme = "daylight",
  onThemeChange,
  children,
}: ThemeProviderProps) {
  const [uncontrolled, setUncontrolled] = useState<ThemeName>(defaultTheme);
  const current = theme ?? uncontrolled;

  const setTheme = useCallback(
    (next: ThemeName) => {
      if (theme === undefined) setUncontrolled(next);
      onThemeChange?.(next);
    },
    [onThemeChange, theme],
  );

  const toggleTheme = useCallback(() => {
    setTheme(current === "daylight" ? "nocturne" : "daylight");
  }, [current, setTheme]);

  useLayoutEffect(() => {
    const root = document.documentElement;
    const previous = root.dataset.theme;
    root.dataset.theme = current;
    return () => {
      if (previous === undefined) delete root.dataset.theme;
      else root.dataset.theme = previous;
    };
  }, [current]);

  const value = useMemo(
    () => ({ theme: current, setTheme, toggleTheme }),
    [current, setTheme, toggleTheme],
  );

  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}

export function useTheme(): ThemeContextValue {
  const value = useContext(ThemeContext);
  if (!value) {
    throw new Error("useTheme must be used within ThemeProvider");
  }
  return value;
}
