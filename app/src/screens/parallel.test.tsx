import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, sampleModules } from "@/ipc/fake";
import type { Cell, ModuleSummary, ParallelChapter, ParallelPane, ParallelRow } from "@/ipc/types";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

/** The two installed Bibles of the fake and two more, so that four can be shown. */
const manyBibles = () => {
  const [, kjv] = sampleModules();
  if (!kjv) throw new Error("the sample has no second Bible");
  return [
    ...sampleModules(),
    { ...kjv, id: "WEB", description: "World English Bible" },
    { ...kjv, id: "ASV", description: "American Standard Version" },
  ];
};

/** The chapter's hidden title, once the panes have arrived. */
const opened = async (name: string) => {
  const h = await screen.findByRole("heading", { level: 1, name });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
  return h;
};

const text = (module: string, verse: number): Cell => ({
  kind: "text",
  book: "John",
  chapters: [3],
  verses: [verse],
  reference: `John 3:${verse}`,
  span: 1,
  blocks: [
    {
      type: "paragraph",
      children: [
        { type: "verse", number: verse },
        { type: "text", text: `${module} says ${verse}`, marks: [] },
      ],
    },
  ],
});

const pane = (module: string, extra: Partial<ParallelPane> = {}): ParallelPane => ({
  module,
  description: `${module} description`,
  direction: "ltr",
  language: "en",
  problem: null,
  empty: false,
  ...extra,
});

const chapter = (panes: ParallelPane[], rows: ParallelRow[]): ParallelChapter => ({
  book: "John",
  bookName: "John",
  chapter: 3,
  title: "John 3",
  previous: null,
  next: null,
  panes,
  rows,
});

describe("Parallel: the screen", () => {
  it("shows the versions side by side with verses level, as the address says", async () => {
    const api = createFakeApi();
    const { container } = renderApp(api, "/read/BSB/John/3?with=KJV&v=2");
    await opened("John 3");
    expect(api.state.parallelAsked).toEqual(["BSB+KJV/John/3"]);
    expect(screen.getByRole("button", { name: "Pane 1: BSB. Change version" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Pane 2: KJV. Change version" })).toBeInTheDocument();
    expect(container).toHaveTextContent("Berean Standard Bible");
    expect(container).toHaveTextContent("King James Version");
    const row = container.querySelector("#v5");
    expect(row).toHaveTextContent("BSB text of John 3:5");
    expect(container).toHaveTextContent("KJV text of John 3:5");
    // The verse in the address is marked, the others are not.
    expect(container.querySelector("#v2")?.className).toContain("surface-sunken");
    expect(container.querySelector("#v3")?.className).not.toContain("surface-sunken");
    // The bar shows the layout switch with Parallel chosen.
    const layout = screen.getByRole("group", { name: "Layout" });
    expect(within(layout).getByRole("button", { name: "Parallel" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

  it("remembers the versions and that they are side by side", async () => {
    const api = createFakeApi({ modules: manyBibles() });
    renderApp(api, "/read/BSB/John/3?with=KJV,WEB");
    await opened("John 3");
    await waitFor(() => expect(api.state.reading.parallel).toBe(true));
    expect(api.state.reading.modules).toEqual(["BSB", "KJV", "WEB"]);
  });

  it("does not add versions read alone to the ones compared", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ modules: manyBibles() });
    renderApp(api, "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    await waitFor(() => expect(api.state.reading.parallel).toBe(true));
    await user.click(screen.getByRole("button", { name: "Single" }));
    // Read WEB alone, then KJV alone.
    for (const id of ["WEB", "KJV"]) {
      await user.click(await screen.findByRole("button", { name: /Change version/ }));
      const row = within(await screen.findByRole("dialog"));
      const { description } = (await api.listModules()).find((m) => m.id === id) ?? {};
      await user.click(row.getByRole("button", { name: `Read in ${description}` }));
      await waitFor(() => expect(api.state.reading.modules[0]).toBe(id));
    }
    await user.click(screen.getByRole("button", { name: "Parallel" }));
    await waitFor(() => expect(api.state.parallelAsked.at(-1)).toBe("KJV+BSB/John/3"));
  });

  it("comes back as it was left", async () => {
    const api = createFakeApi({
      reading: {
        modules: ["BSB", "KJV"],
        parallel: true,
        place: { book: "John", chapter: 3, verse: 4, verseEnd: 4 },
      },
    });
    renderApp(api, "/read");
    await opened("John 3");
    expect(api.state.parallelAsked).toEqual(["BSB+KJV/John/3"]);
    expect(api.state.chaptersAsked).toEqual([]);
  });

  it("turns the pages and keeps the versions", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    await user.click(screen.getByRole("button", { name: "Next chapter" }));
    await opened("John 4");
    expect(api.state.parallelAsked).toContain("BSB+KJV/John/4");
  });

  it("offers a way on when the first version has no such book", async () => {
    renderApp(createFakeApi({ bookless: { BSB: ["Rom"] } }), "/read/BSB/Rom/1?with=KJV");
    expect(await screen.findByText(/BSB has no text for/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Go to Genesis" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Change version" })).toBeInTheDocument();
  });

  it("says when the first version has no text for the chapter", async () => {
    const api = createFakeApi({
      parallel: () => chapter([pane("BSB", { empty: true }), pane("KJV")], []),
    });
    renderApp(api, "/read/BSB/John/3?with=KJV");
    expect(await screen.findByText("BSB has no text for John 3")).toBeInTheDocument();
  });
});

describe("Parallel: the cells", () => {
  it("lets a verse span the rows the other version merged, and leaves gaps empty", async () => {
    const api = createFakeApi({
      parallel: () =>
        chapter(
          [pane("BSB"), pane("OSHB")],
          [
            { label: "1", cells: [text("BSB", 1), { ...text("OSHB", 1), span: 2 } as Cell] },
            { label: "2", cells: [text("BSB", 2), { kind: "covered" }] },
            { label: "3", cells: [text("BSB", 3), { kind: "empty" }] },
            { label: "", cells: [{ kind: "empty" }, text("OSHB", 4)] },
          ],
        ),
    });
    const { container } = renderApp(api, "/read/BSB/John/3?with=OSHB");
    await opened("John 3");
    const cells = Array.from(container.querySelectorAll<HTMLElement>("[data-row]"));
    const rowOf = (needle: string) => {
      const cell = cells.find((c) => c.textContent?.includes(needle));
      return `${cell?.getAttribute("data-row")} / span ${cell?.getAttribute("data-span")}`;
    };
    expect(rowOf("OSHB says 1")).toBe("1 / span 2");
    expect(rowOf("BSB says 2")).toBe("2 / span 1");
    expect(rowOf("OSHB says 4")).toBe("4 / span 1");
    // The covered and the empty cells draw nothing, and the extra row has no verse anchor.
    expect(container.querySelectorAll("#v1, #v2, #v3")).toHaveLength(3);
    expect(container.querySelector("#v4")).toBeNull();
    expect(container).not.toHaveTextContent("OSHB says 2");
  });

  it("gives each pane the direction and language of its version", async () => {
    const api = createFakeApi({
      parallel: () =>
        chapter(
          [pane("BSB"), pane("OSHB", { direction: "rtl", language: "he" })],
          [{ label: "1", cells: [text("BSB", 1), text("OSHB", 1)] }],
        ),
    });
    const { container } = renderApp(api, "/read/BSB/John/3?with=OSHB");
    await opened("John 3");
    expect(container.querySelector("[dir='rtl'][lang='he']")).toHaveTextContent("OSHB says 1");
    expect(container.querySelector("[dir='ltr'][lang='en']")).toHaveTextContent("BSB says 1");
  });

  it("says in a pane that its version has no such book, and the others still show", async () => {
    renderApp(createFakeApi({ bookless: { KJV: ["Rom"] } }), "/read/BSB/Rom/1?with=KJV");
    await opened("Romans 1");
    expect(screen.getByText("KJV has no text for Romans.")).toBeInTheDocument();
    expect(document.body).toHaveTextContent("BSB text of Romans 1:1");
    expect(document.body).not.toHaveTextContent("KJV text of Romans 1:1");
  });

  it("carries Strong's marks only with Study marks on", async () => {
    const off = renderApp(createFakeApi(), "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    expect(off.container.querySelector("[data-strongs]")).toBeNull();
    off.unmount();
    const on = renderApp(
      createFakeApi({ settings: { studyMarks: true } }),
      "/read/BSB/John/3?with=KJV",
    );
    await opened("John 3");
    expect(on.container.querySelector("[data-strongs]")).not.toBeNull();
  });
});

describe("Parallel: the panes", () => {
  it("moves a handle with the arrow keys, never below the narrowest pane", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    const handle = screen.getByRole("separator", { name: "Resize BSB and KJV" });
    expect(handle).toHaveAttribute("aria-valuenow", "50");
    fireEvent.keyDown(handle, { key: "ArrowRight" });
    expect(handle).toHaveAttribute("aria-valuenow", "53");
    fireEvent.keyDown(handle, { key: "ArrowLeft" });
    fireEvent.keyDown(handle, { key: "ArrowLeft" });
    expect(handle).toHaveAttribute("aria-valuenow", "47");
    fireEvent.keyDown(handle, { key: "Tab" });
    expect(handle).toHaveAttribute("aria-valuenow", "47");
    // 280 px of a 1200 px page is 23 %.
    fireEvent.keyDown(handle, { key: "Home" });
    expect(handle).toHaveAttribute("aria-valuenow", "23");
    fireEvent.keyDown(handle, { key: "End" });
    expect(handle).toHaveAttribute("aria-valuenow", "77");
  });

  it("moves a handle with the mouse", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    const handle = screen.getByRole("separator", { name: "Resize BSB and KJV" });
    const wrap = handle.parentElement as HTMLElement;
    wrap.getBoundingClientRect = () => ({ left: 100, width: 1000 }) as DOMRect;
    fireEvent.pointerDown(handle, { pointerId: 1 });
    // Two moves before the screen draws again: the last one counts.
    fireEvent.pointerMove(handle, { clientX: 900 });
    fireEvent.pointerMove(handle, { clientX: 400 });
    await waitFor(() => expect(handle).toHaveAttribute("aria-valuenow", "30"));
    fireEvent.pointerUp(handle);
    fireEvent.pointerMove(handle, { clientX: 800 });
    expect(handle).toHaveAttribute("aria-valuenow", "30");
  });

  it("draws as many panes as fit and says so", async () => {
    const spy = vi
      .spyOn(Element.prototype, "getBoundingClientRect")
      .mockReturnValue({ width: 600, left: 0, top: 0, height: 100 } as DOMRect);
    try {
      const api = createFakeApi({ modules: manyBibles() });
      renderApp(api, "/read/BSB/John/3?with=KJV,WEB");
      await opened("John 3");
      expect(screen.getByText("Only 2 of 3 versions fit")).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Pane 3: WEB. Change version" })).toBeNull();
      const add = screen.getByRole("button", { name: "Add version" });
      expect(add).toBeDisabled();
      fireEvent.click(screen.getByRole("button", { name: "Why no version can be added" }));
      expect(
        await screen.findByText("No room for another pane: each needs 280 px."),
      ).toBeInTheDocument();
    } finally {
      spy.mockRestore();
    }
  });
});

describe("Parallel: choosing the versions", () => {
  it("starts from the Reader with the other installed Bible", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/read/BSB/John/3?v=2");
    await heading();
    await user.click(screen.getByRole("button", { name: "Parallel" }));
    await opened("John 3");
    expect(api.state.parallelAsked).toEqual(["BSB+KJV/John/3"]);
    await waitFor(() => expect(api.state.reading.parallel).toBe(true));
    expect(api.state.reading.place).toMatchObject({ verse: 2 });
  });

  it("starts with the versions last shown beside this one", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({
      modules: manyBibles(),
      reading: { modules: ["BSB", "WEB"], parallel: false, place: { book: "John", chapter: 3 } },
    });
    renderApp(api, "/read/BSB/John/3");
    await heading();
    await user.click(screen.getByRole("button", { name: "Parallel" }));
    await opened("John 3");
    expect(api.state.parallelAsked).toEqual(["BSB+WEB/John/3"]);
  });

  it("goes back to one version, keeping the choice for next time", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/read/BSB/John/3?with=KJV&v=2");
    await opened("John 3");
    await waitFor(() => expect(api.state.reading.parallel).toBe(true));
    await user.click(screen.getByRole("button", { name: "Single" }));
    await heading();
    expect(api.state.chaptersAsked).toEqual(["BSB/John/3"]);
    await waitFor(() => expect(api.state.reading.parallel).toBe(false));
    expect(api.state.reading.modules).toEqual(["BSB", "KJV"]);
  });

  it("offers Parallel only when there is another Bible", async () => {
    const only = sampleModules().filter((m) => m.id !== "KJV");
    renderApp(createFakeApi({ modules: only }), "/read/BSB/John/3");
    await heading();
    const parallel = screen.getByRole("button", { name: "Parallel" });
    expect(parallel).toBeDisabled();
    expect(parallel).toHaveAttribute("title", "Install another Bible to compare");
  });

  it("adds versions, and says when every Bible is shown", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ modules: manyBibles() });
    renderApp(api, "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    await user.click(screen.getByRole("button", { name: "Add version" }));
    const dialog = await screen.findByRole("dialog", { name: "Versions side by side" });
    await user.click(
      within(dialog).getByRole("button", { name: "Show World English Bible beside" }),
    );
    await screen.findByRole("button", { name: "Pane 3: WEB. Change version" });
    expect(api.state.parallelAsked.at(-1)).toBe("BSB+KJV+WEB/John/3");
    await user.click(screen.getByRole("button", { name: "Add version" }));
    const again = await screen.findByRole("dialog", { name: "Versions side by side" });
    await user.click(
      within(again).getByRole("button", { name: "Show American Standard Version beside" }),
    );
    await screen.findByRole("button", { name: "Pane 4: ASV. Change version" });
    // Every installed Bible is shown.
    expect(screen.getByRole("button", { name: "Add version" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Why no version can be added" }));
    expect(await screen.findByText("Every installed Bible is already shown.")).toBeInTheDocument();
    await user.keyboard("{Escape}");
  });

  it("stops at six versions even when more are installed", async () => {
    const user = userEvent.setup();
    const extra = ["NIV", "NET", "YLT"].map(
      (id) => ({ ...manyBibles()[4], id, description: `Bible ${id}` }) as ModuleSummary,
    );
    const api = createFakeApi({ modules: [...manyBibles(), ...extra] });
    // A window wide enough for six panes (jsdom has no layout of its own).
    const wide = vi
      .spyOn(HTMLElement.prototype, "getBoundingClientRect")
      .mockReturnValue({ width: 1848 } as DOMRect);
    onTestFinished(() => wide.mockRestore());
    renderApp(api, "/read/BSB/John/3?with=KJV,WEB,ASV,NIV,NET");
    await opened("John 3");
    expect(screen.getByRole("button", { name: "Add version" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Why no version can be added" }));
    expect(await screen.findByText("Six versions is the most.")).toBeInTheDocument();
    await user.keyboard("{Escape}");
    await user.click(screen.getByRole("button", { name: "Pane 6: NET. Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    // A version already shown cannot be chosen again.
    expect(within(dialog).getAllByText("Shown")).toHaveLength(5);
  });

  it("replaces the version of one pane and keeps the others", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ modules: manyBibles() });
    renderApp(api, "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    await user.click(screen.getByRole("button", { name: "Pane 2: KJV. Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    await user.click(within(dialog).getByRole("button", { name: "Read in World English Bible" }));
    await screen.findByRole("button", { name: "Pane 2: WEB. Change version" });
    expect(api.state.parallelAsked.at(-1)).toBe("BSB+WEB/John/3");
    expect(screen.getByRole("button", { name: "Pane 1: BSB. Change version" })).toBeInTheDocument();
  });

  it("replaces the first version and carries the place over", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ modules: manyBibles() });
    renderApp(api, "/read/BSB/John/3?with=KJV&v=4");
    await opened("John 3");
    await user.click(screen.getByRole("button", { name: "Pane 1: BSB. Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    await user.click(within(dialog).getByRole("button", { name: "Read in World English Bible" }));
    await screen.findByRole("button", { name: "Pane 1: WEB. Change version" });
    expect(api.state.parallelAsked.at(-1)).toBe("WEB+KJV/John/3");
    await waitFor(() =>
      expect(api.state.reading.place).toMatchObject({ book: "John", chapter: 3, verse: 4 }),
    );
  });

  it("has no version chip in the bar: each pane has its own", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    expect(screen.queryByRole("button", { name: "Version BSB. Change version" })).toBeNull();
    expect(screen.getByRole("button", { name: "Pane 1: BSB. Change version" })).toBeInTheDocument();
  });

  it("takes a version away, and with one left goes back to the Reader", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ modules: manyBibles() });
    renderApp(api, "/read/BSB/John/3?with=KJV,WEB");
    await opened("John 3");
    await user.click(screen.getByRole("button", { name: "Add version" }));
    let dialog = await screen.findByRole("dialog", { name: "Versions side by side" });
    await user.click(
      within(dialog).getByRole("button", { name: "Stop showing World English Bible" }),
    );
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: "Pane 3: WEB. Change version" })).toBeNull(),
    );
    await user.click(screen.getByRole("button", { name: "Add version" }));
    dialog = await screen.findByRole("dialog", { name: "Versions side by side" });
    await user.click(
      within(dialog).getByRole("button", { name: "Stop showing King James Version" }),
    );
    await heading();
    expect(api.state.chaptersAsked).toEqual(["BSB/John/3"]);
  });

  it("takes the first version away and the next one carries the place", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/read/BSB/John/3?with=KJV&v=3");
    await opened("John 3");
    await user.click(screen.getByRole("button", { name: "Pane 1: BSB. Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    await user.click(within(dialog).getByRole("button", { name: "Stop showing BSB" }));
    // The Reader's title shows before its chapter is asked for.
    await waitFor(() => expect(api.state.chaptersAsked).toEqual(["KJV/John/3"]));
    expect(screen.getByRole("button", { name: "Version KJV. Change version" })).toBeInTheDocument();
  });

  it("keeps the dialog and says why when the first version cannot be taken away", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ bookless: { KJV: ["John"] } });
    renderApp(api, "/read/BSB/John/3?with=KJV");
    await opened("John 3");
    await user.click(screen.getByRole("button", { name: "Pane 1: BSB. Change version" }));
    const dialog = await screen.findByRole("dialog", { name: "Choose a version" });
    await user.click(within(dialog).getByRole("button", { name: "Stop showing BSB" }));
    expect(await within(dialog).findByText("The version was not changed")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Pane 1: BSB. Change version", hidden: true }),
    ).toBeInTheDocument();
  });
});

describe("Parallel: on a phone", () => {
  beforeEach(() => mockColorScheme(false, true));

  it("reads one version: the address keeps its versions but the screen is the Reader", async () => {
    const api = createFakeApi();
    renderApp(api, "/read/BSB/John/3?with=KJV");
    await heading();
    expect(api.state.parallelAsked).toEqual([]);
    expect(screen.queryByRole("separator")).toBeNull();
    expect(screen.queryByRole("button", { name: /^Pane \d/ })).toBeNull();
  });

  it("opens the place that was left, in one version, and keeps the Parallel choice", async () => {
    const api = createFakeApi({
      reading: {
        modules: ["BSB", "KJV"],
        parallel: true,
        place: { book: "John", chapter: 3 },
      },
    });
    renderApp(api, "/read");
    await heading();
    expect(api.state.chaptersAsked).toEqual(["BSB/John/3"]);
    expect(api.state.reading.parallel).toBe(true);
    expect(api.state.reading.modules).toEqual(["BSB", "KJV"]);
  });
});

describe("Parallel: accessibility", () => {
  it("has no structural problems on a wide window, light and dark, with a dialog open", async () => {
    const user = userEvent.setup();
    const { container } = renderApp(
      createFakeApi({ modules: manyBibles(), settings: { studyMarks: true } }),
      "/read/BSB/John/3?with=KJV&v=2",
    );
    await opened("John 3");
    expect(await violations(container)).toEqual([]);
    document.documentElement.setAttribute("data-theme", "dark");
    expect(await violations(container)).toEqual([]);
    await user.click(screen.getByRole("button", { name: "Add version" }));
    await screen.findByRole("dialog", { name: "Versions side by side" });
    expect(await violations(document.body)).toEqual([]);
    document.documentElement.removeAttribute("data-theme");
    // Three axe passes over two panes: just over the 5 s default on a slow CI runner with coverage on.
  }, 15_000);
});

/** The Reader's title, once its chapter has arrived. */
async function heading() {
  const h = await screen.findByRole("heading", { level: 1, name: "John 3" });
  await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
  return h;
}
