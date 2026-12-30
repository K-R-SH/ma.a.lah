import { act, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useNavigate } from "react-router-dom";
import { createFakeApi } from "@/ipc/fake";
import { mockColorScheme, renderApp } from "@/test/render";

let go: (to: number | string) => void = () => {};
/** The browser's own controls. */
function Browser() {
  const navigate = useNavigate();
  go = (to) => navigate(to as never);
  return null;
}

/** A window whose media queries can change while the app is open. */
function mockWindow(state: { phone: boolean; reducedMotion: boolean }) {
  const listeners = new Set<() => void>();
  window.matchMedia = ((query: string) => ({
    get matches() {
      if (query.includes("reduced-motion")) return state.reducedMotion;
      if (query.includes("max-width")) return state.phone;
      return false;
    },
    media: query,
    addEventListener: (_: string, l: () => void) => listeners.add(l),
    removeEventListener: (_: string, l: () => void) => listeners.delete(l),
  })) as unknown as typeof window.matchMedia;
  return (change: Partial<typeof state>) => {
    Object.assign(state, change);
    for (const l of [...listeners]) l();
  };
}

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
  document.elementFromPoint = () => null;
});
afterEach(() => {
  Reflect.deleteProperty(document, "elementFromPoint");
});

const opened = async () => {
  await screen.findByRole("heading", { level: 1, name: "John 3" });
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
};
const firstVerse = async (n: number) =>
  (await screen.findAllByRole("button", { name: `Verse ${n}` }))[0] as HTMLElement;

it("shows the highlight just given to the verse a link opened, with reduced motion", async () => {
  mockWindow({ phone: false, reducedMotion: true });
  const { container } = renderApp(createFakeApi(), "/read/BSB/John/3?v=3");
  await opened();
  const user = userEvent.setup();
  await user.click(await firstVerse(3));
  await user.click(await screen.findByRole("menuitemradio", { name: "Highlight green" }));
  await screen.findByRole("img", { name: "Highlighted green" });
  expect(container.querySelector(".ml-hl--green")?.textContent ?? "").toMatch(/\w/);
});

it("keeps an unsaved note when a Parallel window is made narrow", async () => {
  const change = mockWindow({ phone: false, reducedMotion: false });
  renderApp(createFakeApi(), "/read/BSB/John/3?with=KJV");
  await opened();
  const user = userEvent.setup();
  await user.click(await firstVerse(3));
  await user.click(await screen.findByRole("menuitem", { name: "Add note" }));
  await user.type(await screen.findByLabelText("Your note"), "A long thought");
  act(() => change({ phone: true }));
  // The page behind the dialog is hidden from screen readers, so look for the screen by itself.
  await waitFor(() => expect(screen.queryByRole("separator", { hidden: true })).toBeNull());
  await waitFor(() => expect(screen.queryByText(/^Loading /)).toBeNull());
  expect(screen.queryByDisplayValue("A long thought")).not.toBeNull();
});

it("asks before Back discards an unsaved note", async () => {
  mockWindow({ phone: false, reducedMotion: false });
  renderApp(createFakeApi(), "/read/BSB/John/2", <Browser />);
  await screen.findByRole("heading", { level: 1, name: "John 2" });
  act(() => go("/read/BSB/John/3"));
  await opened();
  const user = userEvent.setup();
  await user.click(await firstVerse(3));
  await user.click(await screen.findByRole("menuitem", { name: "Add note" }));
  await user.type(await screen.findByLabelText("Your note"), "A long thought");
  act(() => go(-1));
  await waitFor(() => {
    const kept = screen.queryByDisplayValue("A long thought");
    const asked = screen.queryByText("Discard your changes?");
    expect(kept ?? asked).not.toBeNull();
  });
});

it("highlights and quotes the part of a verse that is a canonical title (ASV Hab 3:19)", async () => {
  mockWindow({ phone: false, reducedMotion: false });
  const api = createFakeApi();
  const read = api.getChapter;
  const text = (t: string) => ({ type: "text" as const, text: t, marks: [] });
  api.getChapter = async (...args) => ({
    ...(await read(...args)),
    intro: [],
    blocks: [
      {
        type: "paragraph",
        children: [{ type: "verse", number: 19 }, text("Jehovah, the Lord, is my strength.")],
      },
      { type: "heading", canonical: true, children: [text("For the Chief Musician.")] },
    ],
  });
  const { container } = renderApp(api, "/read/BSB/John/3");
  await opened();
  const user = userEvent.setup();
  await user.click(await firstVerse(19));
  await user.click(await screen.findByRole("menuitemradio", { name: "Highlight green" }));
  await screen.findByRole("img", { name: "Highlighted green" });
  const marked = [...container.querySelectorAll(".ml-hl--green")]
    .map((e) => e.textContent)
    .join(" ");
  expect(marked).toMatch(/Chief Musician/);
  await user.click(await firstVerse(19));
  await user.click(await screen.findByRole("menuitem", { name: "Add note" }));
  await screen.findByLabelText("Your note");
  expect(container.ownerDocument.querySelector(".ml-quote")?.textContent).toMatch(/Chief Musician/);
});

it("opens the menu from the number of an interleaved verse, and marks each line", async () => {
  mockWindow({ phone: false, reducedMotion: false });
  localStorage.clear();
  const api = createFakeApi();
  const { container } = renderApp(api, "/read/BSB/John/3?with=KJV&view=interleaved");
  await opened();
  const user = userEvent.setup();
  const number = await firstVerse(2);
  expect(number.closest("h2")).not.toBeNull();
  await user.click(number);
  await user.click(await screen.findByRole("menuitemradio", { name: "Highlight green" }));
  // Every version that shows the verse takes the colour, and the item is the first version's.
  await waitFor(() =>
    expect(screen.getAllByRole("img", { name: "Highlighted green" })).toHaveLength(2),
  );
  expect(container.querySelectorAll(".ml-hl--green").length).toBeGreaterThan(1);
  expect((await api.listItems({ query: "" }))[0]?.module).toBe("BSB");
});
