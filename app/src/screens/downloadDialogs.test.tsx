import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => mockColorScheme(false));
document.elementFromPoint = () => null;

function open(patch?: (api: ReturnType<typeof createFakeApi>) => void) {
  const api = createFakeApi({ noticeAccepted: true, savedLists: true });
  patch?.(api);
  renderApp(api, "/library");
  return { api, user: userEvent.setup() };
}
const later = () => new Promise((r) => setTimeout(r, 300));

it("returns the focus to Add repository when its dialog is closed", async () => {
  const { user } = open();
  const opener = await screen.findByRole("button", { name: "Add repository" });
  await user.click(opener);
  await screen.findByRole("dialog");
  await later();
  await user.keyboard("{Escape}");
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  await later();
  expect(document.activeElement).toBe(opener);
});

it("returns the focus to Remove when the removal is cancelled", async () => {
  const { user } = open((api) => {
    api.addRepository("Mine", "https://x.test/raw", "https://x.test/zip");
  });
  const opener = await screen.findByRole("button", { name: "Remove Mine" });
  await user.click(opener);
  const dialog = await screen.findByRole("dialog");
  await later();
  await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  await later();
  expect(document.activeElement).toBe(opener);
});

it("names the repository while its list is asked, after it is turned off", async () => {
  const { user } = open((api) => {
    api.getCatalog = () => new Promise(() => {});
  });
  await screen.findByText("American Standard Version");
  await user.click(screen.getByRole("button", { name: "Check for updates" }));
  await screen.findByRole("progressbar", { name: /CrossWire and eBible.org/ });
  for (const name of ["Use CrossWire", "Use eBible.org"])
    await user.click(screen.getByRole("switch", { name }));
  await later();
  expect(screen.queryByRole("progressbar", { name: /from …/ })).toBeNull();
});
