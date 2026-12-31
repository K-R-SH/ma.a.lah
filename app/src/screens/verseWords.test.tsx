import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useLocation } from "react-router-dom";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

/** The number of verse 3, once the chapter is there. */
const number = () => screen.findByRole("button", { name: /^3$|verse 3/i });

/** Every state the history has been given. */
const states: unknown[] = [];
function Seen() {
  states.push(useLocation().state);
  return null;
}

const openWords = async () => {
  await userEvent.click(await number());
  await userEvent.click(await screen.findByRole("menuitem", { name: "Words in this verse" }));
  return screen.findByRole("table");
};

describe("Words of a verse", () => {
  it("lists each word of the verse with its counts", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3");
    const table = await openWords();
    expect(within(table).getByRole("columnheader", { name: "In John" })).toBeInTheDocument();
    expect(within(table).getByText("ἄνωθεν")).toBeInTheDocument();
    expect(
      within(table).getByRole("link", { name: "2 verses in the Bible with G509" }),
    ).toHaveAttribute("href", "/search?q=G509&mode=strongs&in=BSB");
    expect(within(table).getByRole("link", { name: "2 verses in John with G509" })).toHaveAttribute(
      "href",
      "/search?q=G509&mode=strongs&in=BSB&scope=John",
    );
    expect(await violations(document.body)).toEqual([]);
  });

  it("studies a chosen word, with Study marks off too, and returns to the number", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3");
    const table = await openWords();
    await userEvent.click(within(table).getByRole("button", { name: /ἄνωθεν/ }));
    const panel = screen.getByRole("region", { name: "Word study" });
    expect(within(panel).getByText("A word of John 3:3")).toBeInTheDocument();
    await userEvent.click(within(panel).getByRole("button", { name: /^Close/ }));
    await waitFor(async () => expect(await number()).toHaveFocus());
  });

  it("lists the words while the index is still being built", async () => {
    renderApp(createFakeApi({ unindexed: ["BSB"] }), "/read/BSB/John/3");
    const table = await openWords();
    expect(within(table).getByText("ἄνωθεν")).toBeInTheDocument();
    expect(within(table).queryByRole("link")).toBeNull();
    expect(
      screen.getByText("The counts appear when the search index is built."),
    ).toBeInTheDocument();
  });

  it("gives a listed word what the chapter's matching says of it", async () => {
    const api = createFakeApi();
    const real = api.getVerseWords.bind(api);
    vi.spyOn(api, "getVerseWords").mockImplementation(async (module, place) => {
      const found = await real(module, place);
      return {
        ...found,
        words: found.words.map((w) =>
          w.number === "G509" ? { ...w, matched: { strongs: "G509", code: "robinson:ADV" } } : w,
        ),
      };
    });
    renderApp(api, "/read/BSB/John/3");
    const table = await openWords();
    await userEvent.click(within(table).getByRole("button", { name: /ἄνωθεν/ }));
    const panel = screen.getByRole("region", { name: "Word study" });
    expect(await within(panel).findByRole("tab", { name: "Morphology" })).toBeInTheDocument();
  });

  it("moves the focus into the panel for each word chosen by keyboard", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3");
    const choose = async (name: RegExp) => {
      const table = await openWords();
      within(table).getByRole("button", { name }).focus();
      await userEvent.keyboard("{Enter}");
      const panel = screen.getByRole("region", { name: "Word study" });
      await waitFor(() => expect(panel).toHaveFocus());
    };
    await choose(/ἄνωθεν/);
    await choose(/γεννάω/);
  });

  it("leaves the focus on a word of the text chosen after a listed one", async () => {
    renderApp(createFakeApi({ settings: { studyMarks: true } }), "/read/BSB/John/3");
    const table = await openWords();
    within(table)
      .getByRole("button", { name: /ἄνωθεν/ })
      .focus();
    await userEvent.keyboard("{Enter}");
    const panel = screen.getByRole("region", { name: "Word study" });
    await waitFor(() => expect(panel).toHaveFocus());
    const word = screen.getAllByRole("button", { name: "again" })[0] as HTMLElement;
    word.focus();
    await userEvent.keyboard("{Enter}");
    expect(word).toHaveFocus();
  });

  it("carries a listed word to another chapter with nothing the history cannot hold", async () => {
    const api = createFakeApi();
    const real = api.search.bind(api);
    vi.spyOn(api, "search").mockImplementation((query, offset, limit) =>
      real({ ...query, text: "G1080" }, offset, limit),
    );
    renderApp(api, "/read/BSB/John/3", <Seen />);
    const table = await openWords();
    await userEvent.click(within(table).getByRole("button", { name: /γεννάω/ }));
    const panel = () => screen.getByRole("region", { name: "Word study" });
    await userEvent.click(within(panel()).getByRole("tab", { name: "Verses" }));
    await userEvent.click(await within(panel()).findByRole("button", { name: "John 1:13" }));
    await waitFor(() => expect(states.some(Boolean)).toBe(true));
    const carried = states.find(Boolean) as { study: { word: { listedFrom: unknown } } };
    expect(carried.study.word.listedFrom).toBe("moved");
  });

  it("says why there are no counts when the index could not be built", async () => {
    const api = createFakeApi({ unindexed: ["BSB"] });
    const real = api.getVerseWords.bind(api);
    vi.spyOn(api, "getVerseWords").mockImplementation(async (module, place) => ({
      ...(await real(module, place)),
      state: "ready",
      failed: "No space left on device",
    }));
    renderApp(api, "/read/BSB/John/3");
    const table = await openWords();
    expect(within(table).getByText("ἄνωθεν")).toBeInTheDocument();
    expect(screen.getByText(/could not be built. No space left on device/)).toBeInTheDocument();
  });

  it("offers no word list for a Bible without Strong's numbers", async () => {
    renderApp(createFakeApi({ noStrongs: ["BSB"] }), "/read/BSB/John/3");
    await userEvent.click(await number());
    await screen.findByRole("menuitem", { name: "Bookmark" });
    expect(screen.queryByRole("menuitem", { name: "Words in this verse" })).toBeNull();
  });
});
