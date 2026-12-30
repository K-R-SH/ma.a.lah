import { onlineManager } from "@tanstack/react-query";
import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => mockColorScheme(false));
afterEach(() => onlineManager.setOnline(true));
document.elementFromPoint = () => null;

const ready: FakeOptions = { noticeAccepted: true, savedLists: true };
function open(
  options: FakeOptions = ready,
  patch?: (api: ReturnType<typeof createFakeApi>) => void,
) {
  const api = createFakeApi(options);
  patch?.(api);
  renderApp(api, "/library");
  return { api, user: userEvent.setup() };
}
const card = (name: string) => screen.getByRole("region", { name });
const available = () => within(card("Available to download"));
const download = (name: string) =>
  available().findByRole("button", { name: new RegExp(`^Download ${name}`) });

it("forgets the error of a repository that was turned off", async () => {
  const { api, user } = open();
  await download("American Standard Version");
  api.repositories.offline = true;
  const beta = screen.getByRole("switch", { name: "Use CrossWire Beta" });
  await user.click(beta);
  await available().findByText("CrossWire Beta has no list yet");
  await user.click(beta);
  await waitFor(() => expect(beta).toHaveAttribute("aria-checked", "false"));
  expect(available().queryByText(/has no list yet/)).toBeNull();
});

it("keeps a way to cancel when the download's repository is turned off", async () => {
  const { api, user } = open();
  await download("American Standard Version");
  api.repositories.downloadNext = { hold: new Promise(() => {}) };
  await user.click(await download("American Standard Version"));
  await available().findByRole("button", { name: /^Cancel the download/ });
  await user.click(screen.getByRole("switch", { name: "Use CrossWire" }));
  await waitFor(() => expect(screen.queryByText("American Standard Version")).toBeNull());
  expect(screen.queryByRole("button", { name: /^Cancel the download/ })).not.toBeNull();
});

it("still shows that a list is being asked after a second, faster request ends", async () => {
  const { user } = open(ready, (api) => {
    const real = api.getCatalog;
    api.getCatalog = (id, refresh) =>
      id === "crosswire" ? new Promise(() => {}) : real(id, refresh);
  });
  await download("American Standard Version");
  await user.click(screen.getByRole("button", { name: "Check for updates" }));
  await available().findByRole("progressbar", { name: /CrossWire and eBible.org/ });
  await user.click(screen.getByRole("switch", { name: "Use CrossWire Beta" }));
  await available().findByText("A Bible still being tested");
  expect(
    available().queryByRole("progressbar", { name: /Getting the list from CrossWire/ }),
  ).not.toBeNull();
  expect(screen.getByRole("button", { name: "Check for updates" })).toBeDisabled();
});

it("keeps the focus in the card after Clear filters", async () => {
  const { user } = open();
  await download("American Standard Version");
  await user.type(available().getByRole("textbox", { name: "Find" }), "zzz");
  await user.click(await available().findByRole("button", { name: "Clear filters" }));
  await download("American Standard Version");
  expect(card("Available to download").parentElement?.contains(document.activeElement)).toBe(true);
});

it("does not list two languages under one name", async () => {
  const { user } = open(ready, (api) => {
    const real = api.getSavedCatalog;
    api.getSavedCatalog = async (id) => {
      const c = await real(id);
      const like = c?.entries[0];
      if (id === "crosswire" && c && like)
        c.entries.push({
          ...like,
          id: "GreVamvas",
          description: "Modern Greek Bible",
          language: "el",
        });
      return c;
    };
  });
  await download("American Standard Version");
  await user.click(available().getByRole("combobox", { name: "Language" }));
  const names = (await screen.findAllByRole("option")).map((o) => o.textContent);
  expect(names).toEqual([...new Set(names)]);
});

it("does not run a download later after the user cancelled it while offline", async () => {
  const { api, user } = open();
  const button = await download("American Standard Version");
  api.repositories.downloadNext = { hold: new Promise(() => {}) };
  onlineManager.setOnline(false); // what the window's "offline" event does
  await user.click(button);
  await user.click(await available().findByRole("button", { name: /^Cancel the download/ }));
  onlineManager.setOnline(true);
  await new Promise((r) => setTimeout(r, 200));
  // Asked once, at once, and not again after the cancel.
  expect(api.repositories.sent).toEqual(["crosswire/ASV"]);
  expect(await download("American Standard Version")).toBeEnabled();
});

it("does not say all repositories are off when offline", async () => {
  onlineManager.setOnline(false);
  open();
  await new Promise((r) => setTimeout(r, 200));
  expect(available().queryByText("All repositories are off")).toBeNull();
});

it("keeps the focus in the page after a repository is removed", async () => {
  const { user } = open(ready, (api) => {
    api.addRepository("Mine", "https://x.test/raw", "https://x.test/zip");
  });
  await download("American Standard Version");
  await user.click(await screen.findByRole("button", { name: "Remove Mine" }));
  await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Remove" }));
  await waitFor(() => expect(screen.queryByRole("button", { name: "Remove Mine" })).toBeNull());
  await new Promise((r) => setTimeout(r, 200));
  expect(document.activeElement).not.toBe(document.body);
});

it("survives a list whose language code is an ordinary word", async () => {
  // A repository's list sets this text: `Lang=constructor` in one conf of its mods.d.tar.gz.
  open(ready, (api) => {
    const real = api.getSavedCatalog;
    api.getSavedCatalog = async (id) => {
      const c = await real(id);
      const like = c?.entries[0];
      if (id === "crosswire" && c && like)
        c.entries.push({ ...like, id: "Odd", description: "Odd", language: "constructor" });
      return c;
    };
  });
  await new Promise((r) => setTimeout(r, 300));
  expect(screen.queryByRole("heading", { name: "Library" })).not.toBeNull();
  expect(screen.queryByRole("switch", { name: "Use CrossWire" })).not.toBeNull();
});
