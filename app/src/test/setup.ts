import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";
import { toaster } from "@/components/ds/Toaster";

afterEach(() => {
  cleanup();
  // The toasts are kept outside the screens, so they would carry over to the next test.
  toaster.remove();
});

// jsdom watches no sizes, which a menu or a popover does to keep its place.
class Unwatched {
  observe() {}
  unobserve() {}
  disconnect() {}
  takeRecords() {
    return [];
  }
}
globalThis.ResizeObserver ??= Unwatched as unknown as typeof ResizeObserver;
globalThis.IntersectionObserver ??= Unwatched as unknown as typeof IntersectionObserver;

// jsdom counts a frame's time from when its window opened, and performance.now() from when the
// worker started. Timers that compare the two, as a toast's do, would run late by that gap.
const frame = window.requestAnimationFrame.bind(window);
window.requestAnimationFrame = (callback) => frame(() => callback(performance.now()));

// jsdom scrolls nothing, and an open menu scrolls to its choice.
Element.prototype.scrollTo ??= () => {};

// jsdom has no matchMedia; tests that care replace it.
if (!window.matchMedia) {
  window.matchMedia = (query: string) =>
    ({
      matches: false,
      media: query,
      onchange: null,
      addEventListener: () => {},
      removeEventListener: () => {},
      addListener: () => {},
      removeListener: () => {},
      dispatchEvent: () => false,
    }) as MediaQueryList;
}
