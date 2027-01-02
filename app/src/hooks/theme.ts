import { useEffect } from "react";
import type { Settings, Theme } from "@/ipc/types";

const CACHE_KEY = "maalah.theme";

export function resolveTheme(theme: Theme, prefersDark: boolean): "light" | "dark" {
  return theme === "system" ? (prefersDark ? "dark" : "light") : theme;
}

/** Called before the first render with the theme used last time, so the window does not flash. */
export function applyCachedTheme() {
  let theme: Theme = "system";
  try {
    const cached = localStorage.getItem(CACHE_KEY);
    if (cached === "light" || cached === "dark" || cached === "system") theme = cached;
  } catch {
    // no storage: use System
  }
  document.documentElement.setAttribute(
    "data-theme",
    resolveTheme(theme, matchMedia("(prefers-color-scheme: dark)").matches),
  );
}

/** Keep the page's theme and reading size and font in step with the settings, and follow the system theme. */
export function useApplySettings(settings: Settings | undefined) {
  const theme = settings?.theme;
  const textSize = settings?.textSize;
  const dyslexiaFont = settings?.dyslexiaFont;

  useEffect(() => {
    if (!theme) return;
    try {
      localStorage.setItem(CACHE_KEY, theme);
    } catch {
      // no storage: the first paint uses System next time
    }
    const query = matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      document.documentElement.setAttribute("data-theme", resolveTheme(theme, query.matches));
    };
    apply();
    if (theme !== "system") return;
    query.addEventListener("change", apply);
    return () => query.removeEventListener("change", apply);
  }, [theme]);

  useEffect(() => {
    if (textSize) document.documentElement.style.setProperty("--reader-size", `${textSize}px`);
  }, [textSize]);

  useEffect(() => {
    document.documentElement.toggleAttribute("data-dyslexia", !!dyslexiaFont);
  }, [dyslexiaFont]);
}
