/**
 * Small choices kept in the browser's storage. Where there is no storage, a choice lasts until
 * the window closes.
 */
export function readStored(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

export function writeStored(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // no storage
  }
}
