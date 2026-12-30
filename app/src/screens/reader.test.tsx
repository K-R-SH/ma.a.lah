import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

/** The chapter's title, once the chapter itself has arrived (the title shows while it loads). */
const heading = async (name: string) => {
  const h = await screen.findByRole("heading", { level: 1, name });
  await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
  return h;
};

describe("Reader: opening", () => {
  it("opens John 1 in the first Bible when nothing was read before", async () => {
    const api = createFakeApi();
    renderApp(api, "/read");
    expect(await heading("John 1")).toBeInTheDocument();
    expect(api.state.chaptersAsked).toEqual(["BSB/John/1"]);
  });

  it("remembers the chapter that is open", async () => {
    const api = createFakeApi();
    renderApp(api, "/read/BSB/Rom/8?v=28");
    await heading("Romans 8");
    await waitFor(() =>
      expect(api.state.reading.place).toEqual({ book: "Rom", chapter: 8, verse: 28, verseEnd: 28 }),
    );
    expect(api.state.reading.modules).toEqual(["BSB"]);
  });

  it("goes back to the place that was left", async () => {
    const api = createFakeApi({
      reading: { modules: ["KJV"], place: { book: "Ps", chapter: 23, verse: 4 } },
    });
    renderApp(api, "/read");
    expect(await heading("Psalms 23")).toBeInTheDocument();
    expect(api.state.chaptersAsked).toEqual(["KJV/Ps/23"]);
    // The poetry lines are separate lines.
    expect(screen.getByText(/He restores my soul/)).toBeInTheDocument();
  });

  it("says so when no Bible is installed", async () => {
    renderApp(createFakeApi({ modules: [] }), "/read");
    expect(await screen.findByText("No Bible installed")).toBeInTheDocument();
    const link = within(screen.getByRole("main")).getByRole("link", { name: "Library" });
    expect(link).toHaveAttribute("href", "/library");
  });

  it("takes the address as the place, with a verse range marked", async () => {
    const { container } = renderApp(createFakeApi(), "/read/BSB/John/3?v=2-3");
    expect(await heading("John 3")).toBeInTheDocument();
    const marked = Array.from(container.querySelectorAll("mark")).map((m) => m.textContent ?? "");
    expect(marked.join(" ")).toMatch(/He came to Jesus by night/);
    expect(marked.join(" ")).toMatch(/Unless one is born again/);
    expect(marked.join(" ")).not.toMatch(/Nicodemus/);
  });

  it("scrolls to the verse and to the top when there is none", async () => {
    const scroll = vi.fn();
    Element.prototype.scrollIntoView = scroll;
    renderApp(createFakeApi(), "/read/BSB/John/3?v=2");
    await heading("John 3");
    await waitFor(() => expect(scroll).toHaveBeenCalled());
    const element = scroll.mock.contexts[0] as HTMLElement;
    expect(element.id).toBe("v2");
    expect(scroll.mock.calls[0]?.[0]).toMatchObject({ block: "center" });
  });
});

describe("Reader: the text", () => {
  it("shows red letters, verse numbers and notes as the settings say", async () => {
    const { container } = renderApp(createFakeApi(), "/read/BSB/John/3");
    await heading("John 3");
    expect(container.querySelector(".ml-rl")?.textContent).toMatch(/Unless one is born again/);
    expect(screen.getAllByRole("button", { name: /^Verse \d+$/ }).length).toBeGreaterThan(2);
    expect(
      screen.getByRole("heading", { level: 2, name: "Jesus and Nicodemus" }),
    ).toBeInTheDocument();
  });

  it("leaves out red letters and verse numbers when they are off, and keeps the anchors", async () => {
    const { container } = renderApp(
      createFakeApi({ settings: { redLetters: false, verseNumbers: false } }),
      "/read/BSB/John/3",
    );
    await heading("John 3");
    expect(container.querySelector(".ml-rl")).toBeNull();
    expect(screen.queryByRole("button", { name: /^Verse/ })).toBeNull();
    expect(container.querySelector("#v3")).not.toBeNull();
  });

  it("makes words carry their Strong's data only with Study marks on", async () => {
    const off = renderApp(createFakeApi(), "/read/BSB/John/3");
    await heading("John 3");
    expect(off.container.querySelector("[data-strongs]")).toBeNull();
    off.unmount();
    const on = renderApp(createFakeApi({ settings: { studyMarks: true } }), "/read/BSB/John/3");
    await heading("John 3");
    expect(on.container.querySelector("[data-strongs='G444']")).not.toBeNull();
  });

  it("opens a note under the verse and closes it again", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/3");
    const marker = await screen.findByRole("button", { name: "Note a" });
    expect(marker).toHaveAttribute("aria-expanded", "false");
    await user.click(marker);
    expect(marker).toHaveAttribute("aria-expanded", "true");
    expect(screen.getByRole("note")).toHaveTextContent("An invented note on the name.");
    await user.click(marker);
    expect(screen.queryByRole("note")).toBeNull();
  });

  it("shows a cross-reference as text", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3");
    expect(await screen.findByText(/\(John 1:13\)/)).toBeInTheDocument();
  });

  it("sets the direction and language of the module", async () => {
    const { container } = renderApp(
      createFakeApi({ chapters: { "BSB/Ps/3": { direction: "rtl", language: "hbo" } } }),
      "/read/BSB/Ps/3",
    );
    await heading("Psalms 3");
    const text = container.querySelector("[dir='rtl']");
    expect(text).toHaveAttribute("lang", "hbo");
  });

  it("shows the book introduction on chapter 1 only, closed until asked for", async () => {
    const user = userEvent.setup();
    const first = renderApp(createFakeApi(), "/read/BSB/John/1");
    const open = await screen.findByRole("button", { name: "About John" });
    expect(open).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByText("About John.")).toBeNull();
    await user.click(open);
    expect(await screen.findByText("About John.")).toBeInTheDocument();
    first.unmount();
    renderApp(createFakeApi(), "/read/BSB/John/2");
    await heading("John 2");
    expect(screen.queryByText("About John.")).toBeNull();
  });

  it("says when a version has no text for a chapter", async () => {
    renderApp(
      createFakeApi({ chapters: { "BSB/John/1": { empty: true, blocks: [], intro: [] } } }),
      "/read/BSB/John/1",
    );
    expect(await screen.findByText("BSB has no text for John 1")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Next chapter" })).toBeEnabled();
  });

  it("offers the first book and another version where the book is missing", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi({ bookless: { BSB: ["John"] } }), "/read/BSB/John/1");
    expect(await screen.findByText("BSB has no text for John 1")).toBeInTheDocument();
    expect(screen.queryByRole("alert")).toBeNull();
    await user.click(screen.getByRole("button", { name: "Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    await user.click(within(dialog).getAllByRole("button", { name: "Close" })[0] as HTMLElement);
    await user.click(screen.getByRole("button", { name: "Go to Genesis" }));
    await heading("Genesis 1");
  });

  it("returns to where the chapter was scrolled after visiting another screen", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await heading("John 3");
    const main = screen.getByRole("main");
    const nav = screen.getAllByRole("navigation", { name: "Main" })[0] as HTMLElement;
    // The listener starts a frame after the chapter is drawn.
    await act(() => new Promise((done) => requestAnimationFrame(() => done(undefined))));
    main.scrollTop = 420;
    fireEvent.scroll(main);
    await user.click(within(nav).getByRole("link", { name: "Library" }));
    await screen.findByRole("heading", { level: 1, name: "Library" });
    main.scrollTop = 0;
    await user.click(within(nav).getByRole("link", { name: "Read" }));
    await heading("John 3");
    await waitFor(() => expect(main.scrollTop).toBe(420));
  });

  it("names a missing book that the version does not list", async () => {
    const api = createFakeApi({ bookless: { BSB: ["Rom"] } });
    const listBooks = api.listBooks.bind(api);
    api.listBooks = async (m) => (await listBooks(m)).filter((b) => b.osis !== "Rom");
    renderApp(api, "/read/BSB/Rom/1");
    expect(await screen.findByText("BSB has no text for Romans 1")).toBeInTheDocument();
  });

  it("keeps an opened introduction open on coming back", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/1");
    await user.click(await screen.findByRole("button", { name: "About John" }));
    const nav = screen.getAllByRole("navigation", { name: "Main" })[0] as HTMLElement;
    await user.click(within(nav).getByRole("link", { name: "Library" }));
    await screen.findByRole("heading", { level: 1, name: "Library" });
    await user.click(within(nav).getByRole("link", { name: "Read" }));
    expect(await screen.findByRole("button", { name: "About John" })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
  });

  it("says why a chapter could not be opened", async () => {
    renderApp(
      createFakeApi({
        chapterErrors: {
          "BSB/John/1": { code: "needs_key", message: "BSB needs a key before it can be read." },
        },
      }),
      "/read/BSB/John/1",
    );
    const banner = await screen.findByRole("alert");
    expect(banner).toHaveTextContent("This version is locked");
    expect(banner).toHaveTextContent("BSB needs a key before it can be read.");
  });

  it("says there is no such chapter for an address that is wrong", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/99");
    expect(await screen.findByText("There is no such chapter")).toBeInTheDocument();
  });
});

describe("Reader: turning pages", () => {
  it("goes to the next and previous chapter, across books", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/Matt/28");
    await heading("Matthew 28");
    await user.click(screen.getByRole("button", { name: "Next chapter" }));
    expect(await heading("John 1")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Previous chapter" }));
    expect(await heading("Matthew 28")).toBeInTheDocument();
  });

  it("has no previous chapter at the start of the Bible and no next at the end", async () => {
    const first = renderApp(createFakeApi(), "/read/BSB/Gen/1");
    await heading("Genesis 1");
    expect(screen.getByRole("button", { name: "Previous chapter" })).toBeDisabled();
    first.unmount();
    renderApp(createFakeApi(), "/read/BSB/Rom/16");
    await heading("Romans 16");
    expect(screen.getByRole("button", { name: "Next chapter" })).toBeDisabled();
  });

  it("skips a book the version has no text for", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi({ bookless: { BSB: ["John"] } }), "/read/BSB/Matt/28");
    await heading("Matthew 28");
    await user.click(screen.getByRole("button", { name: "Next chapter" }));
    expect(await heading("Romans 1")).toBeInTheDocument();
  });

  it("also turns with Alt+Right and Alt+Left, and not with a dialog open", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/2");
    await heading("John 2");
    fireEvent.keyDown(window, { key: "ArrowRight", altKey: true });
    expect(await heading("John 3")).toBeInTheDocument();
    fireEvent.keyDown(window, { key: "ArrowRight" }); // without Alt nothing happens
    expect(screen.getByRole("heading", { level: 1, name: "John 3" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "John 3. Go to a passage" }));
    fireEvent.keyDown(window, { key: "ArrowLeft", altKey: true });
    expect(
      screen.getByRole("heading", { level: 1, name: "John 3", hidden: true }),
    ).toBeInTheDocument();
    await user.keyboard("{Escape}");
    fireEvent.keyDown(window, { key: "ArrowLeft", altKey: true });
    expect(await heading("John 2")).toBeInTheDocument();
  });
});

describe("Reader: the bar", () => {
  it("shows the book and chapter above the text, as the design does", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await heading("John 3");
    expect(screen.getByText("Chapter 3")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "John 3. Go to a passage" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Text and display settings" })).toHaveAttribute(
      "href",
      "/settings",
    );
  });

  it("turns Study marks on and off, and keeps the choice", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    const { container } = renderApp(api, "/read/BSB/John/3");
    await heading("John 3");
    const toggle = await screen.findByRole("button", { name: "Study marks" });
    expect(toggle).toHaveAttribute("aria-pressed", "false");
    expect(container.querySelector("[data-strongs]")).toBeNull();
    await user.click(toggle);
    expect(toggle).toHaveAttribute("aria-pressed", "true");
    expect(container.querySelector("[data-strongs]")).not.toBeNull();
    await waitFor(() => expect(api.state.settings.studyMarks).toBe(true));
    await user.click(toggle);
    expect(container.querySelector("[data-strongs]")).toBeNull();
  });
});

describe("Reader: on a phone", () => {
  // jsdom has no CSS, so the bar's arrows and the end of the chapter's pager are both in the
  // page here; the stylesheet shows one of them for the width.
  it("ends the chapter with the two ways on, named by chapter", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await heading("John 3");
    const pager = screen.getByRole("navigation", { name: "Chapters" });
    expect(within(pager).getByRole("button", { name: "John 2" })).toBeInTheDocument();
    await user.click(within(pager).getByRole("button", { name: "John 4" }));
    expect(await heading("John 4")).toBeInTheDocument();
  });

  it("crosses a book at the end of the chapter, and has one way at the edges", async () => {
    const first = renderApp(createFakeApi(), "/read/BSB/Gen/1");
    await heading("Genesis 1");
    let pager = screen.getByRole("navigation", { name: "Chapters" });
    expect(
      within(pager)
        .getAllByRole("button")
        .map((b) => b.textContent),
    ).toEqual(["Genesis 2"]);
    first.unmount();
    renderApp(createFakeApi(), "/read/BSB/Matt/28");
    await heading("Matthew 28");
    pager = screen.getByRole("navigation", { name: "Chapters" });
    expect(within(pager).getByRole("button", { name: "John 1" })).toBeInTheDocument();
  });

  it("opens Go to passage as a whole-window sheet with the button at the foot", async () => {
    mockColorScheme(false, true);
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await heading("John 3");
    await user.click(screen.getByRole("button", { name: /Go to a passage/ }));
    const dialog = await screen.findByRole("dialog", { name: "Go to passage" });
    expect(within(dialog).getByText("Book")).toBeInTheDocument();
    // The Old and New Testament switch spans the width, half each, as the design has it.
    const testaments = within(dialog).getByRole("group", { name: "Testament" });
    expect(testaments).toHaveClass("w-full");
    for (const b of within(testaments).getAllByRole("button")) expect(b).toHaveClass("flex-1");
    // The hint about what to try is left out to save room.
    expect(await within(dialog).findByText("John 3")).toBeInTheDocument();
    expect(within(dialog).queryByText(/Try/)).toBeNull();
    const go = within(dialog).getByRole("button", { name: /Go to John 3/ });
    expect(go.closest("form")?.lastElementChild).toContainElement(go);
    await user.click(within(dialog).getByRole("button", { name: "Chapter 5" }));
    await user.click(within(dialog).getByRole("button", { name: /Go to John 5/ }));
    expect(await heading("John 5")).toBeInTheDocument();
  });

  it("has no structural problems in the sheet", async () => {
    mockColorScheme(false, true);
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await heading("John 3");
    await user.click(screen.getByRole("button", { name: /Go to a passage/ }));
    await screen.findByRole("dialog", { name: "Go to passage" });
    expect(await violations(document.body)).toEqual([]);
  });
});

describe("Reader: Go to passage", () => {
  const open = async (route = "/read/BSB/John/1", options = {}) => {
    const user = userEvent.setup();
    const api = createFakeApi(options);
    renderApp(api, route);
    await heading("John 1");
    await user.click(screen.getByRole("button", { name: /Go to a passage/ }));
    const dialog = await screen.findByRole("dialog", { name: "Go to passage" });
    const field = await within(dialog).findByRole("textbox", { name: "Reference" });
    return { user, api, dialog, field };
  };
  const pressed = (el: HTMLElement) => el.getAttribute("aria-pressed") === "true";

  it("keeps a chosen chapter when the answer for the earlier text comes late", async () => {
    const api = createFakeApi();
    const real = api.resolveReference;
    const held: (() => void)[] = [];
    api.resolveReference = (module, text) =>
      new Promise((done) => held.push(() => done(real(module, text))));
    renderApp(api, "/read/BSB/John/3");
    await userEvent.click(await screen.findByRole("button", { name: /Go to a passage/ }));
    const dialog = await screen.findByRole("dialog", { name: "Go to passage" });
    await waitFor(() => expect(held).toHaveLength(1));
    await userEvent.click(await within(dialog).findByRole("button", { name: "Chapter 5" }));
    await act(async () => held[0]?.());
    expect(within(dialog).getByRole("button", { name: /Go to John 5/ })).toBeEnabled();
  });

  it("starts in the field with the current place, selected, and opens what is typed", async () => {
    const { user, field } = await open();
    expect(field).toHaveFocus();
    expect(field).toHaveValue("John 1");
    await user.clear(field);
    await user.type(field, "Rom 8{Enter}");
    expect(await heading("Romans 8")).toBeInTheDocument();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("says how a typed reference reads, and the lists follow it", async () => {
    const { user, dialog, field } = await open();
    await user.clear(field);
    await user.type(field, "rom 8:5");
    expect(await within(dialog).findByText("Romans 8:5")).toBeInTheDocument();
    const books = within(dialog).getByRole("region", { name: "Books" });
    await waitFor(() =>
      expect(pressed(within(books).getByRole("button", { name: "Romans" }))).toBe(true),
    );
    expect(pressed(within(dialog).getByRole("button", { name: "Chapter 8" }))).toBe(true);
    expect(pressed(within(dialog).getByRole("button", { name: "Verse 5" }))).toBe(true);
    expect(within(dialog).getByRole("button", { name: "Go to Romans 8:5" })).toBeEnabled();
  });

  it("opens the verses of a typed range", async () => {
    const { user, field } = await open();
    await user.clear(field);
    await user.type(field, "John 3:2-3{Enter}");
    expect(await heading("John 3")).toBeInTheDocument();
    expect(document.querySelectorAll("mark").length).toBeGreaterThan(0);
  });

  it("says what is wrong, keeps the place, and does not allow going", async () => {
    const { user, dialog, field } = await open();
    await user.clear(field);
    await user.type(field, "John 99");
    expect(await within(dialog).findByText(/John has 21 chapters/)).toBeInTheDocument();
    expect(field).toHaveAttribute("aria-invalid", "true");
    expect(field).toHaveAccessibleDescription(/John has 21 chapters/);
    expect(within(dialog).getByRole("button", { name: /^Go to/ })).toBeDisabled();
    await user.keyboard("{Enter}");
    expect(await within(dialog).findByText(/John has 21 chapters/)).toBeInTheDocument();
    expect(
      screen.getByRole("heading", { level: 1, name: "John 1", hidden: true }),
    ).toBeInTheDocument();
    await user.clear(field);
    expect(
      within(dialog).getByText("Type a reference, or choose from the lists."),
    ).toBeInTheDocument();
  });

  it("opens from the lists, which offer only what exists, and the field follows", async () => {
    const { user, dialog, field } = await open();
    await user.click(within(dialog).getByRole("button", { name: "Old Testament" }));
    await user.click(within(dialog).getByRole("button", { name: "Psalms" }));
    expect(field).toHaveValue("Psalms");
    const chapters = within(dialog).getByRole("region", { name: "Chapters" });
    expect(within(chapters).getAllByRole("button")).toHaveLength(150);
    await user.click(within(dialog).getByRole("button", { name: "Chapter 23" }));
    expect(field).toHaveValue("Psalms 23");
    const verses = within(dialog).getByRole("region", { name: "Verses" });
    expect(within(verses).getAllByRole("button")).toHaveLength(6);
    await user.click(within(dialog).getByRole("button", { name: "Verse 4" }));
    expect(field).toHaveValue("Psalms 23:4");
    await user.click(within(dialog).getByRole("button", { name: "Go to Psalms 23:4" }));
    expect(await heading("Psalms 23")).toBeInTheDocument();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("leaves out books the version has no text for", async () => {
    const { user, dialog } = await open("/read/BSB/John/1", { bookless: { BSB: ["Gen"] } });
    await user.click(within(dialog).getByRole("button", { name: "Old Testament" }));
    const books = within(dialog).getByRole("region", { name: "Books" });
    expect(within(books).queryByRole("button", { name: "Genesis" })).toBeNull();
    expect(within(books).getByRole("button", { name: "Psalms" })).toBeInTheDocument();
  });

  it("starts at the current verse and closes with Escape, back to where it came from", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/3?v=2");
    await heading("John 3");
    const opener = screen.getByRole("button", { name: "John 3. Go to a passage" });
    await user.click(opener);
    const dialog = await screen.findByRole("dialog", { name: "Go to passage" });
    expect(await within(dialog).findByRole("textbox", { name: "Reference" })).toHaveValue(
      "John 3:2",
    );
    expect(pressed(within(dialog).getByRole("button", { name: "Verse 2" }))).toBe(true);
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(opener).toHaveFocus();
  });
});

describe("Reader: changing the version", () => {
  it("keeps the place and remembers the version", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/read/BSB/John/3?v=2");
    await heading("John 3");
    await user.click(screen.getByRole("button", { name: "Version BSB. Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    expect(within(dialog).getByText("Open now")).toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Read in King James Version" }));
    await waitFor(() => expect(api.state.chaptersAsked).toContain("KJV/John/3"));
    await waitFor(() => expect(api.state.reading.modules[0]).toBe("KJV"));
    expect(api.state.reading.place).toMatchObject({ book: "John", chapter: 3, verse: 2 });
    expect(screen.getByRole("button", { name: "Version KJV. Change version" })).toBeInTheDocument();
  });

  it("stays where it is and says why when the other version lacks the book", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ bookless: { KJV: ["Rom"] } });
    renderApp(api, "/read/BSB/Rom/1");
    await heading("Romans 1");
    await user.click(screen.getByRole("button", { name: "Version BSB. Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    await user.click(within(dialog).getByRole("button", { name: "Read in King James Version" }));
    expect(await within(dialog).findByText("The version was not changed")).toBeInTheDocument();
    expect(within(dialog).getByText(/KJV has no text for Rom/)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Version BSB. Change version", hidden: true }),
    ).toBeInTheDocument();
  });

  it("lists only Bibles", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/BSB/John/1");
    await heading("John 1");
    await user.click(screen.getByRole("button", { name: "Version BSB. Change version" }));
    const list = await screen.findByRole("list", { name: "Versions" });
    expect(within(list).getAllByRole("listitem")).toHaveLength(2); // BSB and KJV, no lexicons
  });
});

describe("Reader: the mark on a verse", () => {
  afterEach(() => vi.useRealTimers());

  const marks = (c: HTMLElement) => Array.from(c.querySelectorAll("mark"));

  it("fades after a moment", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const { container } = renderApp(createFakeApi(), "/read/BSB/John/3?v=2");
    await heading("John 3");
    expect(marks(container)[0]).toHaveClass("bg-[var(--phrase-highlight)]");
    await act(async () => {
      await vi.advanceTimersByTimeAsync(3000);
    });
    expect(marks(container)[0]).toHaveClass("bg-transparent");
  });

  it("stays when the person prefers no motion", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const original = window.matchMedia;
    window.matchMedia = ((q: string) => ({
      matches: q.includes("prefers-reduced-motion: reduce"),
      media: q,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    try {
      const { container } = renderApp(createFakeApi(), "/read/BSB/John/3?v=2");
      await heading("John 3");
      await act(async () => {
        await vi.advanceTimersByTimeAsync(5000);
      });
      expect(marks(container)[0]).toHaveClass("bg-[var(--phrase-highlight)]");
    } finally {
      window.matchMedia = original;
    }
  });
});

describe("Reader: accessibility", () => {
  it("has no structural problems in light or dark, and with the dialogs open", async () => {
    const user = userEvent.setup();
    const { container } = renderApp(createFakeApi(), "/read/BSB/John/3?v=2");
    await heading("John 3");
    expect(await violations(container)).toEqual([]);
    document.documentElement.setAttribute("data-theme", "dark");
    expect(await violations(container)).toEqual([]);
    await user.click(screen.getByRole("button", { name: /Go to a passage/ }));
    await screen.findByRole("dialog", { name: "Go to passage" });
    expect(await violations(document.body)).toEqual([]);
    await user.keyboard("{Escape}");
    await user.click(screen.getByRole("button", { name: "Version BSB. Change version" }));
    await screen.findByRole("dialog", { name: "Choose a version" });
    expect(await violations(document.body)).toEqual([]);
    document.documentElement.removeAttribute("data-theme");
  });
});
