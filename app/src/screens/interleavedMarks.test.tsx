import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import type { ParallelRow } from "@/ipc/types";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
  document.elementFromPoint = () => null;
});
afterEach(() => {
  Reflect.deleteProperty(document, "elementFromPoint");
});

/** BSB and KJV where one KJV cell covers verses 1 and 2, so that they are read as one group. */
async function start(view: "interleaved" | "columns") {
  const api = createFakeApi();
  const read = api.getParallel;
  api.getParallel = async (...args) => {
    const data = await read(...args);
    const at = data.rows.findIndex((r) => r.label === "1");
    const one = data.rows[at]?.cells[1];
    const two = data.rows[at + 1]?.cells[1];
    if (one?.kind === "text" && two?.kind === "text") {
      (data.rows[at] as ParallelRow).cells[1] = {
        ...one,
        span: 2,
        verses: [1, 2],
        chapters: [3, 3],
        blocks: [...one.blocks, ...two.blocks],
      };
      (data.rows[at + 1] as ParallelRow).cells[1] = { kind: "covered" };
    }
    return data;
  };
  await api.saveItem({
    id: "",
    kind: "note",
    module: "BSB",
    v11n: "",
    book: "John",
    chapter: 3,
    verse: 2,
    endVerse: 2,
    text: "A thought on verse 2",
    refs: [],
    created: 0,
    updated: 0,
  });
  const q = view === "interleaved" ? "&view=interleaved" : "";
  renderApp(api, `/read/BSB/John/3?with=KJV${q}`);
  await screen.findAllByRole("img", { name: "Has a note" });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
}

async function canEdit(verseButton: string) {
  const user = userEvent.setup();
  await user.click(screen.getAllByRole("button", { name: verseButton })[0] as HTMLElement);
  await screen.findByRole("menuitem", { name: "Add note" });
  expect(screen.queryByRole("menuitem", { name: "Edit note" })).not.toBeNull();
}

it("control: side by side, the note on verse 2 can be opened from the text", async () => {
  await start("columns");
  await canEdit("Verse 2");
});

it("interleaved, the note on the second verse of a group can be opened from the text", async () => {
  await start("interleaved");
  // Each number of the group "1–2" opens its own verse.
  await canEdit("Verse 2");
});
