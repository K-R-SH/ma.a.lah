// Browsers have no names for some codes SWORD modules use.
const LANGUAGE_NAMES: Record<string, string> = {
  grc: "Greek",
  heb: "Hebrew",
  he: "Hebrew",
  hbo: "Hebrew",
};

export function languageName(code: string): string {
  const known = LANGUAGE_NAMES[code.toLowerCase()];
  if (known) return known;
  try {
    return new Intl.DisplayNames(["en"], { type: "language" }).of(code) ?? code;
  } catch {
    return code;
  }
}
