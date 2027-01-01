import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const open = (query: string, options: Parameters<typeof createFakeApi>[0] = {}) => {
  const api = createFakeApi(options);
  renderApp(api, `/search${query}`);
  return api;
};
const field = () => screen.findByRole("combobox", { name: "Search for" });
const results = () => screen.findByRole("list", { name: "Results" });
const references = async () =>
  within(await results())
    .getAllByRole("link")
    .map((a) => a.textContent);
const about = () => screen.findByRole("region", { name: "Word searched" });

describe("Word search", () => {
  it("lists words as they are typed, and searches the highlighted one with the keyboard", async () => {
    const user = userEvent.setup();
    const api = open("?mode=word&lang=el");
    await user.click(await field());
    // Pasted: jsdom loses a doubled letter typed into the field. `e2e/tests/word.spec.ts` types it.
    await user.paste("gennao");
    const option = await screen.findByRole("option", { name: /gennaō etc\./ });
    expect(option).toHaveTextContent("γεννάω");
    expect(option).toHaveTextContent("2 forms");
    expect(screen.getByText("Greek words")).toBeInTheDocument();
    expect(await violations(document.body)).toEqual([]);
    await user.keyboard("{Enter}");
    await results();
    expect(api.state.searches.at(-1)).toMatchObject({
      mode: "strongs",
      match: "any",
      text: "G1080 G509",
    });
    expect(await field()).toHaveValue("gennaō etc.");
    expect(await violations(document.body)).toEqual([]);
  });

  it("searches only the forms left ticked, and follows a related word", async () => {
    const user = userEvent.setup();
    const api = open("?mode=word&lang=el&q=G509&of=G509");
    const card = await about();
    expect(card).toHaveTextContent("from above");
    await user.click(within(card).getByRole("button", { name: /to beget/ }));
    await waitFor(() => expect(api.state.searches.at(-1)?.text).toBe("G1080 G509"));
    await user.click(await screen.findByRole("checkbox", { name: /from above/ }));
    await waitFor(() => expect(api.state.searches.at(-1)?.text).toBe("G1080"));
    expect(await about()).toHaveTextContent("1 of 2 chosen");
    expect(await references()).toHaveLength(3);
    await user.click(screen.getByRole("checkbox", { name: /to beget/ }));
    expect(await screen.findByText("Choose at least one form.")).toBeInTheDocument();
  });

  it("says when nothing matches", async () => {
    const user = userEvent.setup();
    open("?mode=word&lang=he");
    await user.click(await field());
    await user.paste("tovx");
    expect(await screen.findByText(/No Hebrew word matches “tovx”/)).toBeInTheDocument();
  });

  it("drops the chosen word when the language changes", async () => {
    const user = userEvent.setup();
    open("?mode=word&lang=el&q=G509&of=G509");
    await about();
    const language = screen.getByRole("group", { name: "Language of the word" });
    await user.click(within(language).getByRole("button", { name: "Hebrew" }));
    expect(await screen.findByText("Type a word and choose it from the list.")).toBeInTheDocument();
    expect(await field()).toHaveValue("");
  });

  it("offers the word when a word search finds nothing", async () => {
    const user = userEvent.setup();
    const api = open("?q=theos");
    await user.click(await screen.findByRole("button", { name: /Search the Greek word/ }));
    await results();
    expect(api.state.searches.at(-1)).toMatchObject({ match: "any", text: "G2316" });
  });

  it("names a Bible with Strong's numbers when the chosen one has none", async () => {
    open("?mode=word&lang=el&q=G509&of=G509&in=KJV", { noStrongs: ["KJV"] });
    expect(await screen.findByText("KJV has no Strong's data")).toBeInTheDocument();
  });

  const offer = () => screen.queryByRole("button", { name: /Search the (Greek|Hebrew) word/ });

  it("offers no word from an earlier search", async () => {
    const user = userEvent.setup();
    open("?q=theos");
    await screen.findByRole("button", { name: /Search the Greek word/ });
    const words = screen.getByRole("textbox", { name: "Search for" });
    await user.clear(words);
    await user.type(words, "zzz qqq{Enter}");
    await screen.findByText("Nothing found");
    expect(offer()).toBeNull();
    await user.clear(words);
    await user.type(words, "God{Enter}");
    await results();
    expect(offer()).toBeNull();
  });

  it("drops half-typed text and keeps the focus when a related word is followed", async () => {
    const user = userEvent.setup();
    open("?mode=word&lang=el&q=G509&of=G509");
    const card = await about();
    await user.click(await field());
    await user.clear(await field());
    await user.paste("theo");
    await screen.findByRole("option", { name: /theos/ });
    await user.keyboard("{Escape}");
    within(card)
      .getByRole("button", { name: /to beget/ })
      .focus();
    await user.keyboard("{Enter}");
    await waitFor(async () => expect(await about()).toHaveTextContent("gennaō"));
    await waitFor(async () => expect(await field()).toHaveValue("gennaō etc."));
    const region = await about();
    await waitFor(() => expect(document.activeElement).toContainElement(region));
  });

  it("moves to the language of a related word", async () => {
    const user = userEvent.setup();
    const api = createFakeApi({});
    // As in STEP's data, where G2 (Aaron) lists H175.
    const real = api.getWord.bind(api);
    api.getWord = async (number, gloss, module) => {
      const found = await real(number, gloss, module);
      if (!found || number !== "G509") return found;
      return { ...found, related: [{ number: "H216", gloss: "light" }] };
    };
    renderApp(api, "/search?mode=word&lang=el&q=G509&of=G509");
    await user.click(within(await about()).getByRole("button", { name: /light/ }));
    // H216 is already listed as a related word before it is opened: wait for the language itself.
    const group = screen.getByRole("group", { name: "Language of the word" });
    await waitFor(() =>
      expect(within(group).getByRole("button", { name: "Hebrew" })).toHaveAttribute(
        "aria-pressed",
        "true",
      ),
    );
    expect(await about()).toHaveTextContent("H216");
  });
});
