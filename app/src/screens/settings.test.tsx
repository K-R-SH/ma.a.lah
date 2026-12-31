import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const preview = () => screen.getByRole("complementary", { name: "Preview" });

describe("Settings", () => {
  it("starts with the defaults", async () => {
    renderApp(createFakeApi(), "/settings");
    expect(await screen.findByRole("button", { name: "System" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(screen.getByRole("slider", { name: "Text size" })).toHaveValue("19");
    expect(screen.getByRole("switch", { name: "Red letters" })).toBeChecked();
    expect(screen.getByRole("switch", { name: "Verse numbers" })).toBeChecked();
    expect(screen.getByRole("switch", { name: "Study marks" })).not.toBeChecked();
  });

  it("changes the preview while the slider moves, and saves the size", async () => {
    const api = createFakeApi();
    renderApp(api, "/settings");
    const slider = await screen.findByRole("slider", { name: "Text size" });
    fireEvent.change(slider, { target: { value: "24" } });
    expect(await screen.findByText("24 px")).toBeInTheDocument();
    await waitFor(() =>
      expect(within(preview()).getByRole("article")).toHaveStyle({ fontSize: "24px" }),
    );
    await waitFor(() => expect(api.state.settings.textSize).toBe(24));
  });

  it("keeps the size after a restart", async () => {
    const api = createFakeApi();
    const first = renderApp(api, "/settings");
    fireEvent.change(await screen.findByRole("slider", { name: "Text size" }), {
      target: { value: "22" },
    });
    await waitFor(() => expect(api.state.settings.textSize).toBe(22));
    first.unmount();
    renderApp(api, "/settings"); // a new window on the same saved file
    expect(await screen.findByRole("slider", { name: "Text size" })).toHaveValue("22");
  });

  it("applies the reader switches to the preview", async () => {
    const api = createFakeApi();
    renderApp(api, "/settings");
    await screen.findByRole("switch", { name: "Red letters" });
    const article = () => within(preview()).getByRole("article");
    expect(within(article()).getByRole("img", { name: "Verse 3" })).toBeInTheDocument();
    expect(article().querySelector(".ml-rl")).not.toBeNull();
    expect(article()).not.toHaveClass("ml-scripture--study");

    await userEvent.click(screen.getByRole("switch", { name: "Verse numbers" }));
    await userEvent.click(screen.getByRole("switch", { name: "Red letters" }));
    await userEvent.click(screen.getByRole("switch", { name: "Study marks" }));
    await waitFor(() => expect(article()).toHaveClass("ml-scripture--study"));
    expect(within(article()).queryByRole("img", { name: "Verse 3" })).toBeNull();
    expect(article().querySelector(".ml-rl")).toBeNull();
    await waitFor(() =>
      expect(api.state.settings).toMatchObject({
        verseNumbers: false,
        redLetters: false,
        studyMarks: true,
      }),
    );
  });

  it("puts the old value back and says why when saving fails", async () => {
    const api = createFakeApi({ failSave: "The disk is full." });
    renderApp(api, "/settings");
    await userEvent.click(await screen.findByRole("switch", { name: "Red letters" }));
    expect(await screen.findByText("That change was not saved")).toBeInTheDocument();
    expect(screen.getByText("The disk is full.")).toBeInTheDocument();
    expect(screen.getByRole("switch", { name: "Red letters" })).toBeChecked();
  });

  it("opens Help from the Help card and goes back", async () => {
    renderApp(createFakeApi(), "/settings");
    await userEvent.click(await screen.findByRole("link", { name: "Open help" }));
    expect(await screen.findByRole("heading", { name: "Help" })).toBeInTheDocument();
    // Settings stays the marked item while Help is open.
    const rail = screen.getAllByRole("navigation", { name: "Main" })[0] as HTMLElement;
    const settingsItem = Array.from(rail.querySelectorAll("a")).find(
      (a) => a.textContent === "Settings",
    );
    expect(settingsItem).toHaveAttribute("aria-current", "page");
    await userEvent.click(screen.getByRole("button", { name: "Back to Settings" }));
    expect(await screen.findByRole("heading", { name: "Settings" })).toBeInTheDocument();
  });
});

describe("Help", () => {
  it("covers every topic and needs no network", async () => {
    const fetchSpy = vi.spyOn(globalThis, "fetch");
    renderApp(createFakeApi(), "/help");
    const toc = screen.getByRole("navigation", { name: "Contents" });
    const topics = within(toc)
      .getAllByRole("button")
      .map((b) => b.textContent);
    expect(topics).toEqual([
      "Reading a chapter",
      "Going to a passage",
      "Studying words and verses",
      "Comparing versions",
      "Searching",
      "Notes and bookmarks",
      "Cross-references",
      "Adding a Bible",
      "Downloading and updating",
      "Settings",
      "About and licences",
    ]);
    for (const t of topics)
      expect(screen.getByRole("heading", { name: t as string })).toBeInTheDocument();
    expect(fetchSpy).not.toHaveBeenCalled();
  });

  it("moves focus to a section when it is chosen in the contents", async () => {
    renderApp(createFakeApi(), "/help");
    Element.prototype.scrollIntoView = vi.fn();
    await userEvent.click(
      within(screen.getByRole("navigation", { name: "Contents" })).getByRole("button", {
        name: "Adding a Bible",
      }),
    );
    expect(screen.getByRole("heading", { name: "Adding a Bible" })).toHaveFocus();
  });
});
