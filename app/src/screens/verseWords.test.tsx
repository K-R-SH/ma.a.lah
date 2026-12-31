import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

/** The number of verse 3, once the chapter is there. */
const number = () => screen.findByRole("button", { name: /^3$|verse 3/i });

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

  it("offers no word list for a Bible without Strong's numbers", async () => {
    renderApp(createFakeApi({ noStrongs: ["BSB"] }), "/read/BSB/John/3");
    await userEvent.click(await number());
    await screen.findByRole("menuitem", { name: "Bookmark" });
    expect(screen.queryByRole("menuitem", { name: "Words in this verse" })).toBeNull();
  });
});
