// Browsers have no names for some codes SWORD modules use, and call modern Greek plain "Greek".
// A Map, because a code comes from a repository's list and may be any word, such as "constructor".
const LANGUAGE_NAMES = new Map([
  ["grc", "Greek"],
  ["el", "Modern Greek"],
  ["ell", "Modern Greek"],
  ["gre", "Modern Greek"],
  ["heb", "Hebrew"],
  ["he", "Hebrew"],
  ["hbo", "Hebrew"],
]);

export function languageName(code: string): string {
  const known = LANGUAGE_NAMES.get(code.toLowerCase());
  if (known) return known;
  try {
    return new Intl.DisplayNames(["en"], { type: "language" }).of(code) ?? code;
  } catch {
    return code;
  }
}
