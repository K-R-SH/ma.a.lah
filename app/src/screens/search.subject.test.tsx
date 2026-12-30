import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useNavigate } from "react-router-dom";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const open = (query: string, options: Parameters<typeof createFakeApi>[0] = {}) => {
  const api = createFakeApi(options);
  return { api, ...renderApp(api, `/search${query}`) };
};
const field = () => screen.findByRole("textbox", { name: "Search for" });
const topics = () => screen.findByRole("list", { name: "Topics" });
const count = (text: RegExp) =>
  waitFor(() =>
    expect(screen.getAllByRole("status").some((s) => text.test(s.textContent ?? ""))).toBe(true),
  );
const verseLinks = async () =>
  within(await screen.findByRole("list", { name: "Verses" }))
    .getAllByRole("link")
    .map((a) => a.textContent);

describe("Search: subjects", () => {
  it("lists topics with their subheadings, and the headings of the Bible", async () => {
    const user = userEvent.setup();
    const { container } = open("?in=KJV");
    await user.click(await screen.findByRole("button", { name: "Subject" }));
    await user.type(await field(), "birth{Enter}");
    await count(/1 topic and 1 heading for “birth”/);
    expect(screen.getByText("Nave’s Topical Bible is in English.")).toBeInTheDocument();
    expect(within(await topics()).getByRole("heading", { name: "BIRTH" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /New birth 2 verses/ })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
    const headings = screen.getByRole("list", { name: "Headings in KJV" });
    expect(within(headings).getByText("The New Birth")).toBeInTheDocument();
    expect(within(headings).getByRole("link", { name: "John 3:1" })).toHaveAttribute(
      "href",
      "/read/KJV/John/3?v=1",
    );
    // A subject search has no order to choose, and no list of the verses.
    expect(
      screen.queryByRole("combobox", { name: "Order of the results" }),
    ).not.toBeInTheDocument();
    expect(screen.queryByRole("switch")).not.toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "Results" })).not.toBeInTheDocument();
    expect(await violations(container)).toEqual([]);
  });

  it("opens a subheading to its verses, and comes back to it from the Reader", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/search?q=birth&mode=subject&in=KJV", <Back />);
    await user.click(await screen.findByRole("button", { name: /New birth/ }));
    expect(await verseLinks()).toEqual(["John 3:3", "John 3:7"]);
    expect(screen.getByRole("button", { name: /New birth/ })).toHaveAttribute(
      "aria-expanded",
      "true",
    );
    await user.click(screen.getByRole("link", { name: "John 3:7" }));
    await screen.findByRole("heading", { name: "John 3" });
    await user.click(screen.getByRole("button", { name: "History back" }));
    expect(await verseLinks()).toEqual(["John 3:3", "John 3:7"]);
    await user.click(screen.getByRole("button", { name: /New birth/ }));
    expect(screen.queryByRole("list", { name: "Verses" })).not.toBeInTheDocument();
  });

  it("shows four subheadings until all are asked for, and pages long lists", async () => {
    const user = userEvent.setup();
    open("?q=light&mode=subject&in=KJV");
    await topics();
    expect(screen.queryByRole("button", { name: /Given to servants/ })).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Show all 5 subheadings" }));
    expect(screen.getByRole("button", { name: /Given to servants/ })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: /Walking in/ }));
    expect(await verseLinks()).toHaveLength(25);
    const pages = screen.getByRole("navigation", { name: "Pages of verses" });
    await user.click(within(pages).getByRole("button", { name: /next/i }));
    await waitFor(async () => expect(await verseLinks()).toHaveLength(5));
  });

  it("keeps what was shown in full on the way back from the Reader", async () => {
    const user = userEvent.setup();
    const api = createFakeApi();
    renderApp(api, "/search?q=light&mode=subject&in=KJV", <Back />);
    await user.click(await screen.findByRole("button", { name: "Show all 5 subheadings" }));
    await user.click(await screen.findByRole("link", { name: "Genesis 1:1" }));
    await screen.findByRole("heading", { name: "Genesis 1" });
    await user.click(screen.getByRole("button", { name: "History back" }));
    expect(await screen.findByRole("button", { name: /Given to servants/ })).toBeInTheDocument();
  });

  it("goes to the top of the verses when their page is turned, and keeps the focus", async () => {
    const user = userEvent.setup();
    const scrolled = vi.fn();
    Element.prototype.scrollIntoView = scrolled;
    open("?q=light&mode=subject&in=KJV");
    await user.click(await screen.findByRole("button", { name: /Walking in/ }));
    await verseLinks();
    const pages = screen.getByRole("navigation", { name: "Pages of verses" });
    // The last page, where the button just pressed cannot be pressed again.
    await user.click(within(pages).getByRole("button", { name: /next/i }));
    expect(screen.getByRole("list", { name: "Verses" })).toHaveFocus();
    expect(scrolled).toHaveBeenCalledWith({ block: "start" });
    Reflect.deleteProperty(Element.prototype, "scrollIntoView");
  });

  it("pages many topics", async () => {
    const user = userEvent.setup();
    open("?q=lamp&mode=subject&in=KJV");
    expect(within(await topics()).getAllByRole("heading")).toHaveLength(25);
    await count(/30 topics for “lamp”/);
    const pages = screen.getByRole("navigation", { name: "Pages of topics" });
    await user.click(within(pages).getByRole("button", { name: /next/i }));
    await waitFor(async () =>
      expect(within(await topics()).getAllByRole("heading")).toHaveLength(5),
    );
  });

  it("follows a see-also to another subheading", async () => {
    const user = userEvent.setup();
    open("?q=birth&mode=subject&in=KJV");
    await user.click(await screen.findByRole("button", { name: "LIGHT: Walking in" }));
    expect(await field()).toHaveValue("LIGHT  Walking in");
    expect(await screen.findByRole("button", { name: /Walking in 30 verses/ })).toBeInTheDocument();
  });

  it("says when nothing is found, and keeps to the chosen part", async () => {
    const { api } = open("?q=born&mode=subject&in=KJV&scope=ot");
    expect(await screen.findByText("Nothing found")).toBeInTheDocument();
    expect(
      screen.getByText("No topic or heading has “born” in the Old Testament."),
    ).toBeInTheDocument();
    // The verses are not searched at all.
    expect(api.state.searches).toHaveLength(0);
  });

  it("lists topics while a Bible is indexed, then adds its headings", async () => {
    const { api } = open("?q=birth&mode=subject&in=KJV", { unindexed: ["KJV"] });
    await topics();
    expect(screen.getByRole("progressbar")).toBeInTheDocument();
    expect(screen.queryByRole("list", { name: "Headings in KJV" })).not.toBeInTheDocument();
    api.finishIndex("KJV");
    expect(await screen.findByRole("list", { name: "Headings in KJV" })).toBeInTheDocument();
  });

  it("asks for a subject before anything is typed", async () => {
    open("?mode=subject&in=KJV");
    expect(await screen.findByText("Search King James Version")).toBeInTheDocument();
    expect(screen.getByText(/Type a subject/)).toBeInTheDocument();
  });
});

/** The browser's Back, which the app has no control for. */
function Back() {
  const navigate = useNavigate();
  return (
    <button type="button" onClick={() => navigate(-1)}>
      History back
    </button>
  );
}
