import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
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
const open = (query: string, options: Parameters<typeof createFakeApi>[0] = {}) => {
  const api = createFakeApi(options);
  renderApp(api, `/search${query}`);
  return api;
};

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
    expect(screen.getByRole("combobox", { name: "Bible to search" })).toHaveValue("KJV");
    expect(screen.getByRole("combobox", { name: "Part of the Bible" })).toHaveValue("nt");
    await user.selectOptions(screen.getByRole("combobox", { name: "Part of the Bible" }), "ot");
    expect(await screen.findByText("Nothing found")).toBeInTheDocument();
    expect(screen.getByText(/No verse of the King James Version in the Old/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: /^Berean Standard Bible/ }));
    await waitFor(() => expect(api.state.searches.at(-1)?.module).toBe("BSB"));
  });

  it("searches a typed range, and keeps the results when the next one is not understood", async () => {
    const user = userEvent.setup();
    open("?q=born");
    await count(/3 verses/);
    await user.selectOptions(screen.getByRole("combobox", { name: "Part of the Bible" }), "range");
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
    expect(screen.getByRole("option", { name: "In: KJV · no strong's data" })).toBeInTheDocument();
  });

  it("shows a build with its progress and runs the search when it is done", async () => {
    const api = open("?q=born", { unindexed: ["BSB"] });
    const bar = await screen.findByRole("progressbar", {
      name: "Building the search index for the BSB…",
    });
    expect(bar).toHaveAttribute("aria-valuenow", "25");
    expect(screen.getByRole("option", { name: "In: BSB · building index" })).toBeInTheDocument();
    act(() => api.finishIndex("BSB"));
    await count(/3 verses/);
  });

  it("says why a build failed", async () => {
    const api = open("?q=born", { unindexed: ["BSB"] });
    await screen.findByRole("progressbar");
    act(() => api.finishIndex("BSB", "The search index failed: the disk is full."));
    expect(await screen.findByText(/the disk is full/)).toBeInTheDocument();
  });

  it("shows 100 verses and 100 more on request", async () => {
    const user = userEvent.setup();
    open("?q=light");
    await count(/150 verses/);
    expect(await references()).toHaveLength(100);
    await user.click(screen.getByRole("button", { name: "Show 50 more" }));
    await waitFor(async () => expect(await references()).toHaveLength(150));
    expect(screen.queryByRole("button", { name: /more$/ })).not.toBeInTheDocument();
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
