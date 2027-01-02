import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});
afterEach(() => {
  Reflect.deleteProperty(document, "elementFromPoint");
});
// Ark asks what is under the pointer, which jsdom cannot say. Not for a whole test: axe asks too.
const noPointer = () => {
  document.elementFromPoint = () => null;
};
const hasPointer = () => Reflect.deleteProperty(document, "elementFromPoint");

async function start(
  route = "/read/BSB/John/3",
  options: FakeOptions = {},
  api = createFakeApi(options),
) {
  const view = renderApp(api, route);
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
  await screen.findByRole("button", { name: "Verse 3" }).catch(() => null);
  return { api, ...view };
}

async function crossReferences(verse: number) {
  noPointer();
  await userEvent.click(await screen.findByRole("button", { name: `Verse ${verse}` }));
  await userEvent.click(await screen.findByRole("menuitem", { name: "Cross-references" }));
  hasPointer();
  return screen.findByRole("region", { name: "Cross-references" });
}

const preview = (name: string) => screen.findByRole("dialog", { name });

it("lists the tables and the Treasury's entry, and passes axe", async () => {
  const { container } = await start();
  const dock = await crossReferences(3);
  expect(await within(dock).findByText("Gospel harmony")).toBeInTheDocument();
  expect(within(dock).getByText("Jesus and Nicodemus")).toBeInTheDocument();
  expect(within(dock).getByRole("button", { name: /^Matthew 4:4/ })).toBeInTheDocument();
  expect(within(dock).getByText("Treasury of Scripture Knowledge")).toBeInTheDocument();
  expect(within(dock).getByText("without.")).toHaveStyle({ fontWeight: "700" });
  expect(within(dock).getByRole("button", { name: /^Isaiah 40:12-14/ })).toBeInTheDocument();
  // One that cannot be read stays as text.
  expect(within(dock).getByText("see above")).toBeInTheDocument();
  expect(within(dock).queryByRole("button", { name: "see above" })).toBeNull();
  expect(await violations(container)).toEqual([]);
});

it("previews several verses, each once, and closes one at a time", async () => {
  await start();
  const dock = await crossReferences(3);
  const first = await within(dock).findByRole("button", { name: /^Matthew 4:4/ });
  noPointer();
  await userEvent.click(first);
  const matthew = await preview("Matthew 4:4");
  expect(await within(matthew).findByText(/The words of Matthew 4:4/)).toBeInTheDocument();
  expect(first).toHaveAttribute("aria-expanded", "true");
  await userEvent.click(first);
  await userEvent.click(within(dock).getByRole("button", { name: /^Isaiah 40:12-14/ }));
  await preview("Isaiah 40:12");
  expect(screen.getAllByRole("dialog")).toHaveLength(2);

  await userEvent.click(within(matthew).getByRole("button", { name: "Close preview" }));
  await waitFor(() => expect(screen.getAllByRole("dialog")).toHaveLength(1));
  expect(first).toHaveFocus();
});

it("minimises, restores and resizes a preview from the keyboard", async () => {
  await start();
  const dock = await crossReferences(3);
  noPointer();
  await userEvent.click(await within(dock).findByRole("button", { name: /^Matthew 4:4/ }));
  const panel = await preview("Matthew 4:4");
  const corner = within(panel).getByRole("button", { name: /Resize preview/ });
  const width = () => panel.closest<HTMLElement>(".ml-float")?.style.getPropertyValue("--width");
  const before = width();
  // The panel takes the focus a frame after it shows: later, it would take it from the corner.
  await waitFor(() => expect(panel).toHaveFocus());
  corner.focus();
  await userEvent.keyboard("{ArrowRight}");
  await waitFor(() => expect(width()).not.toBe(before));

  await userEvent.click(within(panel).getByRole("button", { name: "Minimise" }));
  await waitFor(() => expect(panel).toHaveAttribute("data-minimized"));
  await userEvent.click(within(panel).getByRole("button", { name: "Restore" }));
  await waitFor(() => expect(panel).not.toHaveAttribute("data-minimized"));
});

it("keeps a preview while the text moves, and opens its passage", async () => {
  await start();
  const dock = await crossReferences(3);
  noPointer();
  await userEvent.click(await within(dock).findByRole("button", { name: /^Matthew 4:4/ }));
  const panel = await preview("Matthew 4:4");
  await userEvent.click(within(panel).getByRole("button", { name: "Open passage" }));
  await screen.findByRole("heading", { level: 1, name: "Matthew 4" });
  expect(await preview("Matthew 4:4")).toBeInTheDocument();
  // The new passage starts with nothing docked.
  expect(screen.queryByRole("region", { name: "Cross-references" })).toBeNull();
});

it("says so when the Treasury is removed, and still shows the tables", async () => {
  await start("/read/BSB/John/3", { noTreasury: true });
  const dock = await crossReferences(3);
  expect(await within(dock).findByText("The Treasury is not installed")).toBeInTheDocument();
  expect(within(dock).getByRole("link", { name: "Open Library" })).toBeInTheDocument();
  expect(within(dock).getByRole("button", { name: /^Matthew 4:4/ })).toBeInTheDocument();
});

it("says when a verse has none, and closes back to the number", async () => {
  await start();
  const dock = await crossReferences(2);
  expect(
    await within(dock).findByText("There are no cross-references for this verse."),
  ).toBeInTheDocument();
  await userEvent.click(within(dock).getByRole("button", { name: "Close cross-references" }));
  expect(screen.getByRole("button", { name: "Verse 2" })).toHaveFocus();
});

it("holds one panel at a time with the word study", async () => {
  await start("/read/BSB/John/3", { settings: { studyMarks: true } });
  await crossReferences(3);
  noPointer();
  await userEvent.click(screen.getByRole("button", { name: "Now there was a man" }));
  expect(await screen.findByRole("region", { name: "Word study" })).toBeInTheDocument();
  expect(screen.queryByRole("region", { name: "Cross-references" })).toBeNull();

  await userEvent.click(screen.getByRole("button", { name: "Verse 3" }));
  await userEvent.click(await screen.findByRole("menuitem", { name: "Cross-references" }));
  expect(await screen.findByRole("region", { name: "Cross-references" })).toBeInTheDocument();
  await waitFor(() => expect(screen.queryByRole("region", { name: "Word study" })).toBeNull());
});

it("previews a reference in a note, and leaves one outside a note as text", async () => {
  const api = createFakeApi();
  const chapter = api.getChapter.bind(api);
  api.getChapter = async (...args) => {
    const found = await chapter(...args);
    found.blocks.push({
      type: "paragraph",
      children: [
        {
          type: "note",
          number: 9,
          label: "z",
          children: [
            {
              type: "reference",
              target: "Deut.8.3",
              children: [{ type: "text", text: "Deuteronomy 8:3", marks: [] }],
            },
          ],
        },
      ],
    });
    return found;
  };
  await start("/read/BSB/John/3", {}, api);
  expect(screen.queryByRole("button", { name: "(John 1:13)" })).toBeNull();
  noPointer();
  await userEvent.click(await screen.findByRole("button", { name: "Note z" }));
  await userEvent.click(screen.getByRole("button", { name: /^Deuteronomy 8:3/ }));
  await preview("Deuteronomy 8:3");
});
