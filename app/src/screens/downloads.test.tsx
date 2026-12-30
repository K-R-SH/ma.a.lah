import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => mockColorScheme(false));

// jsdom has no layout. A toast that hears a click asks what is under the pointer.
document.elementFromPoint = () => null;

const ready: FakeOptions = { noticeAccepted: true, savedLists: true };

function open(options: FakeOptions = ready) {
  const api = createFakeApi(options);
  const view = renderApp(api, "/library");
  return { api, user: userEvent.setup(), ...view };
}

const card = (name: string) => screen.getByRole("region", { name });
const available = () => within(card("Available to download"));
const installed = () => within(card("Installed"));
const download = (name: string) =>
  available().findByRole("button", { name: new RegExp(`^Download ${name}`) });

describe("Downloading modules", () => {
  it("sends nothing until the user asks and accepts the notice, which is shown once", async () => {
    const { api, user } = open({});
    await available().findByText("No list yet");
    expect(api.repositories.sent).toEqual([]);

    await user.click(available().getByRole("button", { name: "Get the lists" }));
    const notice = await screen.findByRole("dialog", { name: "Before you connect" });
    await user.click(within(notice).getByRole("button", { name: "Cancel" }));
    expect(api.repositories.sent).toEqual([]);

    await user.click(screen.getByRole("button", { name: "Check for updates" }));
    await user.click(
      within(await screen.findByRole("dialog", { name: "Before you connect" })).getByRole(
        "button",
        { name: "Continue" },
      ),
    );
    await available().findByText("American Standard Version");
    expect(api.repositories.sent).toEqual(["list crosswire", "list ebible"]);

    await user.click(await download("American Standard Version"));
    expect(screen.queryByRole("dialog", { name: "Before you connect" })).toBeNull();
  });

  it("downloads a module, which then shows as installed", async () => {
    const { user } = open();
    await user.click(await download("American Standard Version"));
    expect(await installed().findByText("American Standard Version")).toBeInTheDocument();
    expect(await screen.findByText("Added American Standard Version")).toBeInTheDocument();
    expect(available().queryByRole("button", { name: /Download American/ })).toBeNull();
  });

  it("shows how far a download is, runs one at a time, and cancels", async () => {
    const { api, user } = open();
    await download("American Standard Version");
    api.repositories.downloadNext = { hold: new Promise(() => {}) };
    await user.click(await download("American Standard Version"));
    expect(await available().findByRole("progressbar", { name: "Downloading" })).toHaveAttribute(
      "aria-valuenow",
      "42",
    );
    expect(await download("World English Bible")).toBeDisabled();

    // Leaving the screen and coming back finds it still running.
    await user.click(screen.getAllByRole("link", { name: "Settings" })[0] as HTMLElement);
    await user.click(screen.getAllByRole("link", { name: "Library" })[0] as HTMLElement);
    await user.click(
      await available().findByRole("button", {
        name: "Cancel the download of American Standard Version",
      }),
    );
    expect(await download("American Standard Version")).toBeEnabled();
    expect(screen.queryByText(/was not downloaded/)).toBeNull();
    expect(installed().queryByText("American Standard Version")).toBeNull();
  });

  it("says why a download failed and can try again", async () => {
    const { api, user } = open();
    await download("American Standard Version");
    api.repositories.downloadNext = {
      fail: { code: "download_failed", message: "The connection was lost." },
    };
    await user.click(await download("American Standard Version"));
    const banner = await available().findByRole("alert");
    expect(banner).toHaveTextContent("American Standard Version was not downloaded");
    expect(banner).toHaveTextContent("The connection was lost. Your library is unchanged.");
    await user.click(within(banner).getByRole("button", { name: "Try again" }));
    expect(await installed().findByText("American Standard Version")).toBeInTheDocument();
  });

  it("updates an installed module after saying what changes", async () => {
    const { user } = open();
    expect(await installed().findByText(/Version 2\.9 → 3\.1 on CrossWire/)).toBeInTheDocument();
    await user.click(installed().getByRole("button", { name: "Update King James Version" }));
    const dialog = screen.getByRole("dialog", { name: "Update King James Version?" });
    expect(dialog).toHaveTextContent("Version 2.9 on this device will be replaced by 3.1");
    await user.click(within(dialog).getByRole("button", { name: "Update" }));
    await waitFor(() => expect(installed().queryByRole("button", { name: /^Update/ })).toBeNull());
    expect(await screen.findByText("Updated King James Version")).toBeInTheDocument();
  });

  it("keeps the keyboard's place when the pressed button goes away", async () => {
    const { api, user } = open();
    api.repositories.downloadNext = { hold: new Promise(() => {}) };
    (await download("American Standard Version")).focus();
    await user.keyboard("{Enter}");
    await available().findByRole("progressbar", { name: "Downloading" });
    await waitFor(() => expect(document.activeElement).not.toBe(document.body));
    expect(document.activeElement).toContainElement(card("Available to download"));
  });

  it("marks what cannot be used and filters by kind, language and text", async () => {
    const { user } = open();
    await available().findByText("A locked translation");
    expect(available().getByText("Needs a key")).toBeInTheDocument();
    expect(available().getByText("Format not read yet")).toBeInTheDocument();
    // English to begin with.
    expect(available().queryByText("Byzantine Greek New Testament")).toBeNull();

    await user.click(available().getByRole("button", { name: "Lexicons" }));
    expect(available().getByText("Easton's Bible Dictionary")).toBeInTheDocument();
    expect(available().queryByText("American Standard Version")).toBeNull();

    await user.type(available().getByRole("textbox", { name: "Find" }), "nothing like this");
    expect(available().getByText("Nothing matches")).toBeInTheDocument();
    await user.click(available().getByRole("button", { name: "Clear filters" }));
    expect(available().getByText("Byzantine Greek New Testament")).toBeInTheDocument();
  });

  it("keeps the saved list when a repository cannot be reached", async () => {
    const { api, user } = open();
    await available().findByText("American Standard Version");
    api.repositories.offline = true;
    await user.click(screen.getByRole("button", { name: "Check for updates" }));
    expect(await available().findByText("CrossWire cannot be reached")).toBeInTheDocument();
    expect(available().getByText("American Standard Version")).toBeInTheDocument();
    expect(available().getAllByText(/saved on 26 Dec 2026/).length).toBeGreaterThan(0);
  });

  it("says when there is no list and nothing answers", async () => {
    const { user } = open({ noticeAccepted: true, offline: true });
    await user.click(await available().findByRole("button", { name: "Get the lists" }));
    expect(await available().findByText(/cannot be reached, and none/)).toBeInTheDocument();
    expect(available().getByRole("button", { name: "Try again" })).toBeInTheDocument();
  });

  it("turns repositories on and off, and adds and removes one", async () => {
    const { api, user } = open();
    await available().findByText("World English Bible");
    const repositories = within(card("Repositories"));
    await user.click(repositories.getByRole("switch", { name: "Use eBible.org" }));
    await waitFor(() => expect(available().queryByText("World English Bible")).toBeNull());

    await user.click(repositories.getByRole("switch", { name: "Use CrossWire Beta" }));
    expect(await available().findByText("A Bible still being tested")).toBeInTheDocument();
    expect(api.repositories.sent).toEqual(["list crosswire-beta"]);

    await user.click(repositories.getByRole("button", { name: "Add repository" }));
    const dialog = await screen.findByRole("dialog", { name: "Add repository" });
    const field = (name: string) => within(dialog).getByRole("textbox", { name });
    await user.type(field("Name"), "My church");
    await user.type(field("List folder address"), "https://modules.example.org/raw");
    await user.type(field("Module folder address"), "http://modules.example.org/zip");
    expect(within(dialog).getByRole("alert")).toHaveTextContent("starts with https://");
    expect(within(dialog).getByRole("button", { name: "Add" })).toBeDisabled();
    await user.clear(field("Module folder address"));
    await user.type(field("Module folder address"), "https://modules.example.org/zip");
    await user.click(within(dialog).getByRole("button", { name: "Add" }));
    await repositories.findByText("modules.example.org");

    await user.click(repositories.getByRole("button", { name: "Remove My church" }));
    const confirm = screen.getByRole("dialog", { name: "Remove My church?" });
    await user.click(within(confirm).getByRole("button", { name: "Remove" }));
    await waitFor(() => expect(repositories.queryByText("modules.example.org")).toBeNull());
  });

  it("says when every repository is off", async () => {
    const { user } = open();
    await available().findByText("World English Bible");
    const repositories = within(card("Repositories"));
    await user.click(repositories.getByRole("switch", { name: "Use CrossWire" }));
    await user.click(repositories.getByRole("switch", { name: "Use eBible.org" }));
    expect(await available().findByText("All repositories are off")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Check for updates" })).toBeDisabled();
  });

  it("has no accessibility violations", async () => {
    const { container } = open();
    await available().findByText("American Standard Version");
    expect(await violations(container)).toEqual([]);
  });
});
