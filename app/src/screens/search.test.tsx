import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useNavigate } from "react-router-dom";
import { IpcError } from "@/ipc/api";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const field = () => screen.findByRole("textbox", { name: "Search for" });
const results = () => screen.findByRole("list", { name: "Results" });
const references = async () =>
  within(await results())
    .getAllByRole("link")
    .map((a) => a.textContent);
/** The count line, which is a live region. */
const count = (text: RegExp) =>
  waitFor(() =>
    expect(screen.getAllByRole("status").some((s) => text.test(s.textContent ?? ""))).toBe(true),
  );
const menu = (name: string) => screen.getByRole("combobox", { name });
async function pick(user: ReturnType<typeof userEvent.setup>, name: string, option: string) {
  await user.click(menu(name));
  await user.click(await screen.findByRole("option", { name: option }));
}
const open = (query: string, options: Parameters<typeof createFakeApi>[0] = {}) => {
  const api = createFakeApi(options);
  renderApp(api, `/search${query}`);
  return api;
};

/** The browser's Back, which the app has no control for. */
function Back() {
  const navigate = useNavigate();
  return (
    <button type="button" onClick={() => navigate(-1)}>
      History back
    </button>
  );
}

describe("Search", () => {
  it("is opened from the navigation and searches what is typed with the keyboard", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/library");
    await user.click(screen.getAllByRole("link", { name: "Search" })[0] as HTMLElement);
    expect(await screen.findByText("Search Berean Standard Bible")).toBeInTheDocument();
    expect(api.state.searches).toHaveLength(0);
    await user.type(await field(), "born again{Enter}");
    await count(/2 verses contain all of the words “born again” in the Berean Standard Bible/);
    expect(await references()).toEqual(["John 3:3", "John 3:7"]);
    expect((await results()).querySelectorAll("mark")).toHaveLength(4);
  });

  it("does not search an empty field, and Clear empties it", async () => {
    const user = userEvent.setup();
    const api = open("?q=born");
    await results();
    await user.click(screen.getByRole("button", { name: "Clear" }));
    expect(await screen.findByText("Search Berean Standard Bible")).toBeInTheDocument();
    await user.type(await field(), "   {Enter}");
    expect(api.state.searches).toHaveLength(1);
  });

  it("keeps the search in the address and changes it with the controls", async () => {
    const user = userEvent.setup();
    const api = open("?q=born+again&mode=phrase&in=KJV&scope=nt");
    await count(/contain the phrase “born again” in the New Testament in the King James/);
    expect(screen.getByRole("button", { name: "Phrase" })).toHaveAttribute("aria-pressed", "true");
    expect(menu("Bibles to search")).toHaveTextContent("In: KJV");
    expect(menu("Part of the Bible")).toHaveTextContent("New Testament");
    await pick(user, "Part of the Bible", "Old Testament");
    expect(await screen.findByText("Nothing found")).toBeInTheDocument();
    expect(screen.getByText(/No verse of the King James Version in the Old/)).toBeInTheDocument();
    await user.click(screen.getByRole("checkbox", { name: /^Berean Standard Bible/ }));
    await waitFor(() => expect(api.state.searches.at(-1)?.modules).toEqual(["KJV", "BSB"]));
    await user.click(screen.getByRole("checkbox", { name: /^King James Version/ }));
    await waitFor(() => expect(api.state.searches.at(-1)?.modules).toEqual(["BSB"]));
  });

  it("searches a group of books from the scope menu", async () => {
    const user = userEvent.setup();
    const api = open("?q=born");
    await count(/3 verses/);
    await pick(user, "Part of the Bible", "Gospels and Acts");
    await count(/3 verses contain “born” in the Gospels and Acts in the Berean/);
    expect(api.state.searches.at(-1)?.scope).toEqual({
      kind: "range",
      text: "Matt;Mark;Luke;John;Acts",
    });
    expect(menu("Part of the Bible")).toHaveTextContent("Gospels and Acts");
    expect(screen.queryByRole("textbox", { name: "Book or range" })).not.toBeInTheDocument();
    await pick(user, "Part of the Bible", "Paul’s letters");
    expect(await screen.findByText("Nothing found")).toBeInTheDocument();
  });

  it("cannot choose a group the Bible has no book of", async () => {
    const user = userEvent.setup();
    open("?q=born", { bookless: { BSB: ["Gen", "Ps"] } });
    await results();
    await user.click(menu("Part of the Bible"));
    const off = async (name: string) =>
      (await screen.findByRole("option", { name })).getAttribute("aria-disabled");
    await waitFor(async () => expect(await off("Pentateuch")).toBe("true"));
    expect(await off("Wisdom and poetry")).toBe("true");
    expect(await off("Gospels and Acts")).not.toBe("true");
  });

  it("reads quotes, OR, a left-out word and a star in Words mode", async () => {
    const user = userEvent.setup();
    open("?q=born");
    await count(/3 verses/);
    const run = async (query: string) => {
      await user.clear(await field());
      await user.type(await field(), `${query}{Enter}`);
    };
    await run('"born again" -kingdom');
    await count(/1 verse matches “"born again" -kingdom” in the Berean/);
    expect(await references()).toEqual(["John 3:7"]);
    await run("kingd* OR marvel");
    await count(/2 verses match “kingd\* OR marvel”/);
  });

  it("finds other forms where the switch is on, and remembers it", async () => {
    const user = userEvent.setup();
    const api = open("?q=borne");
    expect(await screen.findByText("Nothing found")).toBeInTheDocument();
    await user.click(screen.getByRole("switch", { name: "Other forms of a word" }));
    await count(/3 verses contain “borne”/);
    expect((await api.getSettings()).wordForms).toEqual(["BSB"]);
    await user.click(screen.getByRole("button", { name: "Phrase" }));
    await waitFor(() => expect(api.state.searches.at(-1)?.forms).toBe(false));
    expect(screen.queryByRole("switch")).not.toBeInTheDocument();
  });

  it("goes back to the search before, not to the same one, after the switch", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/search?q=born", <Back />);
    await count(/3 verses contain “born”/);
    await user.clear(await field());
    await user.type(await field(), "born again{Enter}");
    await count(/2 verses/);
    await user.click(screen.getByRole("switch", { name: "Other forms of a word" }));
    await user.click(screen.getByRole("button", { name: "History back" }));
    await count(/3 verses contain “born”/);
  });

  it("names what it cannot read, and keeps the results", async () => {
    const user = userEvent.setup();
    open("?q=born");
    await count(/3 verses/);
    await user.clear(await field());
    await user.type(await field(), "-world{Enter}");
    expect(await screen.findByText("Add a word to look for")).toBeInTheDocument();
    expect(screen.getByText("-world only says what to leave out.")).toBeInTheDocument();
    expect(await references()).toHaveLength(3);
  });

  it("leaves no other Bible's verses under a group the chosen one lacks", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    const search = api.search.bind(api);
    api.search = async (query, offset, limit) => {
      if (query.modules.join() === "KJV")
        throw new IpcError("invalid_scope", "no text for that list of books");
      return search(query, offset, limit);
    };
    renderApp(api, "/search?q=born&scope=Matt-Acts");
    await results();
    await pick(user, "Bibles to search", "King James Version");
    // The second tick builds on the first, so that one has to be in the address by then.
    await waitFor(() => expect(menu("Bibles to search")).toHaveTextContent("In: BSB, KJV"));
    await user.click(screen.getByRole("option", { name: "Berean Standard Bible" }));
    expect(await screen.findByText("KJV has no text in the Gospels and Acts")).toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "Results" })).not.toBeInTheDocument();
  });

  it("sorts by relevance, from the first page, and not for a number", async () => {
    const user = userEvent.setup();
    const api = open("?q=born&page=1");
    await count(/3 verses/);
    const before = await references();
    await pick(user, "Order of the results", "Sort: Relevance");
    await waitFor(() => expect(api.state.searches.at(-1)?.sort).toBe("relevance"));
    await waitFor(async () => expect(await references()).not.toEqual(before));
    expect((await references()).sort()).toEqual([...before].sort());
    await user.click(screen.getByRole("button", { name: "Strong's number" }));
    await waitFor(() =>
      expect(
        screen.queryByRole("combobox", { name: "Order of the results" }),
      ).not.toBeInTheDocument(),
    );
  });

  it("searches a typed range, and keeps the results when the next one is not understood", async () => {
    const user = userEvent.setup();
    open("?q=born");
    await count(/3 verses/);
    await pick(user, "Part of the Bible", "Book or range…");
    // The closing menu takes the focus back a frame later. Typing before that would lose the
    // field to it, and the letters would choose from the menu.
    await waitFor(() => expect(menu("Part of the Bible")).toHaveFocus());
    const range = screen.getByRole("textbox", { name: "Book or range" });
    await user.type(range, "john 3");
    expect(await screen.findByText("John 3")).toBeInTheDocument();
    await user.keyboard("{Enter}");
    await count(/2 verses contain “born” in john 3/);
    expect(range.isConnected).toBe(true);
    await user.clear(range);
    await user.type(range, "nowhere{Enter}");
    expect(await screen.findByText(/"nowhere" is not a book or passage/)).toBeInTheDocument();
    expect(await references()).toEqual(["John 3:3", "John 3:7"]);
  });

  it("asks for G or H before a number, and names a number that was searched", async () => {
    const user = userEvent.setup();
    open("?mode=strongs");
    await user.type(await field(), "509{Enter}");
    expect(await screen.findByText(/Write G \(Greek\) or H \(Hebrew\)/)).toBeInTheDocument();
    await user.clear(await field());
    await user.type(await field(), "g0509{Enter}");
    await count(/2 verses contain G0509/);
    expect(await screen.findByText("ἄνωθεν")).toBeInTheDocument();
  });

  it("offers the numbers the matched words carry, and searches one of them", async () => {
    const user = userEvent.setup();
    const api = open("?q=born+again&mode=phrase");
    const panel = await screen.findByRole("region", { name: "Matches by Strong's number" });
    expect(within(panel).getByText(/G509 · anōthen · 2 verses/)).toBeInTheDocument();
    await user.click(within(panel).getByRole("button", { name: "Search every verse with G509" }));
    await waitFor(() =>
      expect(api.state.searches.at(-1)).toMatchObject({ mode: "strongs", text: "G509" }),
    );
    expect(await field()).toHaveValue("G509");
  });

  it("says when a Bible has no Strong's data", async () => {
    open("?q=G509&mode=strongs&in=KJV", { noStrongs: ["KJV"] });
    expect(await screen.findByText("KJV has no Strong's data")).toBeInTheDocument();
    expect(await screen.findByText(/such as BSB/)).toBeInTheDocument();
    expect(menu("Bibles to search")).toHaveTextContent("In: KJV · no strong's data");
  });

  it("shows a build with its progress and runs the search when it is done", async () => {
    const api = open("?q=born", { unindexed: ["BSB"] });
    const bar = await screen.findByRole("progressbar", {
      name: "Building the search index for the BSB…",
    });
    expect(bar).toHaveAttribute("aria-valuenow", "25");
    expect(menu("Bibles to search")).toHaveTextContent("In: BSB · building index");
    act(() => api.finishIndex("BSB"));
    await count(/3 verses/);
  });

  it("says why a build failed, and tries again only when asked to", async () => {
    const user = userEvent.setup();
    const api = open("?q=born", { unindexed: ["BSB"] });
    await screen.findByRole("progressbar");
    act(() => api.finishIndex("BSB", "The search index failed: the disk is full."));
    expect(await screen.findByText(/the disk is full/)).toBeInTheDocument();
    const asked = api.state.searches.length;
    await new Promise((done) => setTimeout(done, 800));
    expect(api.state.searches).toHaveLength(asked);
    await user.type(await field(), "{Enter}");
    await count(/3 verses/);
  });

  it("shows 25 verses a page, with the pages to choose from", async () => {
    const user = userEvent.setup();
    open("?q=light");
    await count(/150 verses/);
    expect(await references()).toHaveLength(25);
    const first = (await references())[0];
    const pages = screen.getByRole("navigation", { name: "Pages of results" });
    expect(screen.getByText("Page 1 of 6")).toBeInTheDocument();
    await user.click(within(pages).getByRole("button", { name: "Next page" }));
    expect(await screen.findByText("Page 2 of 6")).toBeInTheDocument();
    await waitFor(async () => expect((await references())[0]).not.toBe(first));
    await user.click(within(pages).getByRole("button", { name: /(^| )6$/ }));
    expect(await screen.findByText("Page 6 of 6")).toBeInTheDocument();
    await waitFor(async () => expect(await references()).toHaveLength(25));
    // A new search starts at its first page.
    await user.clear(await field());
    await user.type(await field(), "born{Enter}");
    await count(/3 verses/);
    expect(screen.queryByRole("navigation", { name: "Pages of results" })).toBeNull();
  });

  it("shows the last search again on coming back", async () => {
    const user = userEvent.setup();
    const api = open("?q=light&page=3&in=KJV");
    await count(/150 verses/);
    await user.click(screen.getAllByRole("link", { name: "Library" })[0] as HTMLElement);
    await user.click(screen.getAllByRole("link", { name: "Search" })[0] as HTMLElement);
    await count(/150 verses/);
    expect(await field()).toHaveValue("light");
    expect(screen.getByText("Page 3 of 6")).toBeInTheDocument();
    expect(api.state.searches.at(-1)?.modules).toEqual(["KJV"]);
  });

  it("forgets a search that was cleared", async () => {
    const user = userEvent.setup();
    open("?q=born");
    await results();
    await user.click(screen.getByRole("button", { name: "Clear" }));
    await user.click(screen.getAllByRole("link", { name: "Library" })[0] as HTMLElement);
    await user.click(screen.getAllByRole("link", { name: "Search" })[0] as HTMLElement);
    expect(await screen.findByText("Search Berean Standard Bible")).toBeInTheDocument();
  });

  it("offers to go to a typed reference", async () => {
    const user = userEvent.setup();
    open("?q=John+3:3");
    expect(await screen.findByText("John 3:3 is a verse reference")).toBeInTheDocument();
    expect(screen.queryByText("Nothing found")).toBeNull();
    await user.click(screen.getByRole("link", { name: "Go to John 3:3" }));
    expect(await screen.findByRole("heading", { level: 1, name: "John 3" })).toBeInTheDocument();
  });

  it("does not offer to go to a word that is also a book", async () => {
    open("?q=john");
    await screen.findByText("Nothing found");
    await new Promise((done) => setTimeout(done, 50));
    expect(screen.queryByRole("link", { name: /^Go to/ })).toBeNull();
  });

  it("opens a result in the Reader, in the Bible that was searched", async () => {
    const user = userEvent.setup();
    const api = open("?q=born+again&in=KJV");
    await user.click(await screen.findByRole("link", { name: "John 3:3" }));
    expect(await screen.findByRole("heading", { name: "John 3" })).toBeInTheDocument();
    await waitFor(() => expect(api.state.chaptersAsked).toContain("KJV/John/3"));
  });

  it("opens from the Reader with the Bible being read", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/KJV/John/3");
    await user.click(await screen.findByRole("link", { name: "Search this Bible" }));
    expect(await screen.findByText("Search King James Version")).toBeInTheDocument();
  });

  it("is offered when what is typed to go to is not a reference", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/read/BSB/John/3");
    await user.click(await screen.findByRole("button", { name: /Go to a passage/ }));
    const reference = await screen.findByRole("textbox", { name: "Reference" });
    await user.clear(reference);
    await user.type(reference, "born again");
    await user.click(await screen.findByRole("link", { name: "Search for it instead" }));
    await count(/2 verses/);
  });

  it("puts the side column above the results in a narrow window", async () => {
    mockColorScheme(false, true);
    open("?q=born+again");
    await results();
    expect(screen.getByRole("button", { name: "Strong's" })).toBeInTheDocument();
    expect(screen.queryByRole("region", { name: "Search in" })).not.toBeInTheDocument();
    expect(screen.getByRole("region", { name: /Matches/ })).toBeInTheDocument();
  });

  it("has no accessibility violations", async () => {
    const { container } = renderApp(createFakeApi(), "/search?q=born+again");
    await results();
    await screen.findByRole("region", { name: "Matches by Strong's number" });
    expect(await violations(container)).toEqual([]);
  });
});

describe("Search in several Bibles", () => {
  const box = (name: RegExp) => screen.getByRole("checkbox", { name });
  const asked = (api: ReturnType<typeof createFakeApi>) => api.state.searches.at(-1)?.modules;

  it("starts with the versions side by side in Parallel, one row a verse", async () => {
    const api = createFakeApi();
    await api.setReadingState({
      modules: ["KJV", "BSB"],
      compared: ["KJV", "BSB"],
      parallel: true,
      place: null,
      view: "normal",
      differences: false,
    });
    renderApp(api, "/search?q=born+again");
    await count(/^2 verses contain all of the words “born again”$/);
    expect(asked(api)).toEqual(["KJV", "BSB"]);
    expect(await references()).toEqual(["John 3:3", "John 3:7"]);
    const [row] = within(await results()).getAllByRole("listitem");
    expect(within(row as HTMLElement).getByText("KJV")).toBeInTheDocument();
    expect(within(row as HTMLElement).getByText("BSB")).toBeInTheDocument();
    expect(menu("Bibles to search")).toHaveTextContent("In: KJV, BSB");
    expect(menu("Order of the results")).toBeDisabled();
    expect(screen.getByText("Sorting by relevance needs one Bible.")).toBeInTheDocument();
  });

  it("starts with the one being read, and keeps the last one ticked", async () => {
    const user = userEvent.setup();
    const api = open("?q=born");
    await count(/3 verses/);
    expect(asked(api)).toEqual(["BSB"]);
    await user.click(box(/^Berean Standard Bible/));
    expect(box(/^Berean Standard Bible/)).toBeChecked();
    expect(asked(api)).toEqual(["BSB"]);
  });

  it("names a Bible that is still being indexed or cannot answer", async () => {
    const api = open("?q=born&in=BSB,KJV", { unindexed: ["KJV"] });
    await count(/3 verses/);
    expect(screen.getByText("Still indexing KJV")).toBeInTheDocument();
    act(() => api.finishIndex("KJV"));
    await waitFor(() => expect(screen.queryByText("Still indexing KJV")).not.toBeInTheDocument());
  });

  it("names a Bible without Strong's data beside the results of the others", async () => {
    open("?q=G509&mode=strongs&in=BSB,KJV", { noStrongs: ["KJV"] });
    expect(await screen.findByText("Not searched: KJV")).toBeInTheDocument();
    expect(screen.getByText("KJV has no Strong's data.")).toBeInTheDocument();
    await count(/2 verses contain G509/);
  });

  it("does not say none has Strong's data while the one with it is indexed", async () => {
    const api = open("?q=G509&mode=strongs&in=BSB,KJV", { unindexed: ["BSB"], noStrongs: ["KJV"] });
    expect(await screen.findByText("Still indexing BSB")).toBeInTheDocument();
    expect(screen.queryByText(/chosen Bibles has Strong's data/)).not.toBeInTheDocument();
    expect(screen.queryByText("Nothing found")).not.toBeInTheDocument();
    act(() => api.finishIndex("BSB"));
    await count(/2 verses contain G509/);
  });

  it("tries a Bible's failed index again on Enter while the others answer", async () => {
    const user = userEvent.setup();
    const api = open("?q=born&in=BSB,KJV", { unindexed: ["KJV"] });
    await count(/3 verses/);
    act(() => api.finishIndex("KJV", "The disk is full."));
    expect(await screen.findByText("Not searched: KJV")).toBeInTheDocument();
    await user.type(await field(), "{Enter}");
    await waitFor(() => expect(screen.queryByText("Not searched: KJV")).not.toBeInTheDocument());
  });

  it("reads a typed range in whichever chosen Bible has it", async () => {
    const user = userEvent.setup();
    open("?q=born&in=BSB,KJV", { noOldTestament: ["BSB"] });
    await count(/3 verses/);
    await pick(user, "Part of the Bible", "Book or range…");
    await waitFor(() => expect(menu("Part of the Bible")).toHaveFocus());
    await user.type(screen.getByRole("textbox", { name: "Book or range" }), "gen");
    expect(await screen.findByText("Genesis", {}, { timeout: 3000 })).toBeInTheDocument();
  });

  it("chooses them in a sheet on a phone", async () => {
    const user = userEvent.setup();
    mockColorScheme(false, true);
    const api = open("?q=born");
    await count(/3 verses/);
    await user.click(screen.getByRole("button", { name: "In: BSB" }));
    await user.click(box(/^King James Version/));
    await waitFor(() => expect(asked(api)).toEqual(["BSB", "KJV"]));
    expect(screen.getByText("At least one stays ticked.")).toBeInTheDocument();
    expect(await violations(document.body)).toEqual([]);
  });
});

describe("the word study and search", () => {
  it("counts the verses with the number and searches it", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ settings: { studyMarks: true } });
    renderApp(api, "/read/BSB/John/3");
    await user.click(await screen.findByRole("button", { name: "again" }));
    expect(await screen.findByText("2 verses")).toBeInTheDocument();
    expect(screen.getByText("In the New Testament")).toBeInTheDocument();
    await user.click(screen.getByRole("link", { name: "Search G509" }));
    await count(/2 verses contain G509/);
  });

  it("shows neither while the Bible has no index", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({ settings: { studyMarks: true }, unindexed: ["BSB"] });
    renderApp(api, "/read/BSB/John/3");
    await user.click(await screen.findByRole("button", { name: "again" }));
    expect(await screen.findByText("ἄνωθεν")).toBeInTheDocument();
    expect(screen.queryByRole("link", { name: /^Search G/ })).not.toBeInTheDocument();
    expect(screen.queryByText("In the New Testament")).not.toBeInTheDocument();
  });
});

describe("Search: what is typed", () => {
  it("takes a Strong's number typed among words as a number search", async () => {
    const api = open("?q=G509");
    await waitFor(() =>
      expect(api.state.searches.at(-1)).toMatchObject({ mode: "strongs", text: "G509" }),
    );
  });

  it("does not add a second article to a version's name", async () => {
    const byz = { description: "The New Testament in Greek" };
    const api = createFakeApi();
    const modules = await api.listModules();
    Object.assign(modules.find((m) => m.id === "BSB") ?? {}, byz);
    renderApp({ ...api, listModules: () => Promise.resolve(modules) }, "/search?q=zzzz");
    expect(await screen.findByText(/No verse of The New Testament in Greek/)).toBeInTheDocument();
  });
});

describe("Search: after a typed Strong's number", () => {
  it("searches the next words as words", async () => {
    const user = userEvent.setup();
    const api = open("?q=light");
    for (const text of ["G509", "love"]) {
      await user.clear(await field());
      await user.type(await field(), `${text}{Enter}`);
      await waitFor(() => expect(api.state.searches.at(-1)?.text).toBe(text));
    }
    expect(api.state.searches.at(-1)).toMatchObject({ mode: "words", text: "love" });
  });
});

describe("Search: choosing Search while on it", () => {
  it("does not forget the last search, which only Clear does", async () => {
    const user = userEvent.setup();
    open("?q=born");
    await results();
    const nav = (name: string) => screen.getAllByRole("link", { name })[0] as HTMLElement;
    await user.click(nav("Search"));
    await user.click(nav("Library"));
    await screen.findByRole("heading", { name: "Library" });
    await user.click(nav("Search"));
    expect(await references()).not.toHaveLength(0);
  });
});
