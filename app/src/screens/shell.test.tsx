import { act, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import { createFakeApi } from "@/ipc/fake";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  document.documentElement.removeAttribute("data-theme");
  mockColorScheme(false);
});

const rail = () => screen.getAllByRole("navigation", { name: "Main" })[0] as HTMLElement;
const inRail = (name: string) => {
  const el = Array.from(rail().querySelectorAll("a")).find((a) => a.textContent === name);
  if (!el) throw new Error(`no ${name} in the navigation`);
  return el;
};

describe("navigation", () => {
  it("lists the five items of the design and marks the open screen", async () => {
    renderApp(createFakeApi(), "/library");
    const labels = Array.from(rail().querySelectorAll("a"))
      .map((a) => a.textContent)
      .filter((t) => t !== "ma.a.lah");
    expect(labels).toEqual(["Read", "Search", "Library", "Notes & bookmarks", "Settings"]);
    expect(inRail("Library")).toHaveAttribute("aria-current", "page");
    expect(inRail("Read")).not.toHaveAttribute("aria-current");
  });

  it("opens a screen when it is chosen", async () => {
    renderApp(createFakeApi(), "/read");
    await userEvent.click(inRail("Library"));
    expect(await screen.findByRole("heading", { name: "Library" })).toBeInTheDocument();
    expect(inRail("Library")).toHaveAttribute("aria-current", "page");
  });

  it("shows Notes as unavailable and does not open it", async () => {
    renderApp(createFakeApi(), "/library");
    for (const name of ["Notes & bookmarks"]) {
      const item = inRail(name);
      expect(item).toHaveAttribute("aria-disabled", "true");
      await userEvent.click(item);
    }
    expect(screen.getByRole("heading", { name: "Library" })).toBeInTheDocument();
    expect(inRail("Library")).toHaveAttribute("aria-current", "page");
  });

  it("can be used with the keyboard alone", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read");
    // Tab through the rail: brand, Read, Search, Library.
    const library = inRail("Library");
    for (let i = 0; i < 6 && document.activeElement !== library; i++) await user.tab();
    expect(library).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(await screen.findByRole("heading", { name: "Library" })).toBeInTheDocument();
    inRail("Settings").focus();
    await user.keyboard("{Enter}");
    expect(await screen.findByRole("heading", { name: "Settings" })).toBeInTheDocument();
  });

  it("offers the same items in the tab bar used under 640px", () => {
    renderApp(createFakeApi(), "/read");
    const bars = screen.getAllByRole("navigation", { name: "Main" });
    expect(bars).toHaveLength(2);
    const tabs = Array.from((bars[1] as HTMLElement).querySelectorAll("a")).map(
      (a) => a.textContent,
    );
    expect(tabs).toEqual(["Read", "Search", "Library", "Notes", "Settings"]);
  });

  it("sends unknown addresses to Read", async () => {
    renderApp(createFakeApi(), "/nowhere");
    expect(await screen.findByRole("heading", { name: "John 1" })).toBeInTheDocument();
    expect(inRail("Read")).toHaveAttribute("aria-current", "page");
  });
});

describe("theme", () => {
  it("System follows the operating system, including a switch while the app is open", async () => {
    const os = mockColorScheme(false);
    renderApp(createFakeApi({ settings: { theme: "system" } }));
    await waitFor(() => expect(document.documentElement.getAttribute("data-theme")).toBe("light"));
    act(() => os.set(true));
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    act(() => os.set(false));
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
  });

  it("a fixed theme ignores the operating system", async () => {
    const os = mockColorScheme(true);
    renderApp(createFakeApi({ settings: { theme: "light" } }));
    await waitFor(() => expect(document.documentElement.getAttribute("data-theme")).toBe("light"));
    act(() => os.set(false));
    expect(document.documentElement.getAttribute("data-theme")).toBe("light");
  });

  it("changes at once when chosen in Settings, without a restart", async () => {
    const api = createFakeApi({ settings: { theme: "light" } });
    renderApp(api, "/settings");
    await userEvent.click(await screen.findByRole("button", { name: "Dark" }));
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
    await waitFor(() => expect(api.state.settings.theme).toBe("dark"));
  });
});

describe("the sidebar", () => {
  it("hides on the Reader only, so no screen is left without a way out", async () => {
    localStorage.setItem("maalah.sidebar-hidden", "1");
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await screen.findByRole("button", { name: "Show sidebar" });
    expect(document.querySelector(".ml-rail")).toBeNull();
    await user.click(screen.getByRole("link", { name: "Text and display settings" }));
    await screen.findByRole("heading", { name: "Settings" });
    expect(document.querySelector(".ml-rail")).not.toBeNull();
    await user.click(inRail("Read"));
    await screen.findByRole("button", { name: "Show sidebar" });
    expect(document.querySelector(".ml-rail")).toBeNull();
  });

  it("is hidden from the Reader bar for more room, comes back, and is remembered", async () => {
    const user = userEvent.setup();
    const first = renderApp(createFakeApi(), "/read/BSB/John/3");
    await user.click(await screen.findByRole("button", { name: "Hide sidebar" }));
    // Only the tab bar of the phone layout is left; the rail is gone from the page.
    expect(screen.getAllByRole("navigation", { name: "Main" })).toHaveLength(1);
    expect(document.querySelector(".ml-rail")).toBeNull();
    expect(screen.getByRole("button", { name: "Show sidebar" })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    first.unmount();
    // The choice is kept for the next start.
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await user.click(await screen.findByRole("button", { name: "Show sidebar" }));
    expect(document.querySelector(".ml-rail")).not.toBeNull();
    expect(screen.getByRole("button", { name: "Hide sidebar" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
  });
});

describe("scroll keys", () => {
  it("scrolls the screen while nothing has the keyboard, and leaves Tab alone", async () => {
    renderApp(createFakeApi(), "/library");
    await screen.findByRole("heading", { name: "Library" });
    const main = screen.getByRole("main");
    const scrollBy = vi.fn();
    main.scrollBy = scrollBy;
    Object.defineProperty(main, "clientHeight", { value: 500 });
    const user = userEvent.setup();
    await user.keyboard("{PageDown}{ArrowUp}");
    expect(scrollBy.mock.calls).toEqual([[{ top: 450 }], [{ top: -40 }]]);
    // Shift with an arrow grows a text selection; Shift with Space goes back a page.
    await user.keyboard("{Shift>}{ArrowDown}{End}{/Shift}");
    expect(scrollBy).toHaveBeenCalledTimes(2);
    await user.keyboard("{Shift>} {/Shift}");
    expect(scrollBy).toHaveBeenLastCalledWith({ top: -450 });
    scrollBy.mockClear();
    inRail("Library").focus();
    await user.keyboard("{PageDown}");
    expect(scrollBy).not.toHaveBeenCalled();
  });
});
