/** The colours a line can take, each with its own light and dark value in `tokens.css`. */
export const SWATCHES = [
  { id: "ink", name: "Ink" },
  { id: "red", name: "Red" },
  { id: "orange", name: "Orange" },
  { id: "blue", name: "Blue" },
  { id: "magenta", name: "Magenta" },
  { id: "green", name: "Green" },
  { id: "teal", name: "Teal" },
  { id: "purple", name: "Purple" },
] as const;

const NAMED = ["passive", "middle", "masculine", "feminine"];

/** A colour as CSS: a swatch by its token, a custom value as it is. */
export function cssOf(colour: string): string {
  if (colour.startsWith("#")) return colour;
  const known = SWATCHES.some((s) => s.id === colour) || NAMED.includes(colour);
  return colour === "ink" || !known ? "var(--ink)" : `var(--gram-${colour})`;
}

/** The two pages a custom colour is used on as typed (`--surface` in each theme). */
const PAGES = { light: "#fbf8f0", dark: "#1d1b16" } as const;

function luminance(hex: string): number {
  const [r = 0, g = 0, b = 0] = [1, 3, 5].map((at) => {
    const c = Number.parseInt(hex.slice(at, at + 2), 16) / 255;
    return c <= 0.040_45 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

const contrast = (a: string, b: string) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
};

/** What to say about how a custom colour reads on each page: easy from 3:1. */
export function seenOn(colour: string): string {
  const say = (page: keyof typeof PAGES) =>
    `${contrast(colour, PAGES[page]) < 3 ? "Hard" : "Easy"} to see on the ${page} page.`;
  return `${say("light")} ${say("dark")}`;
}
