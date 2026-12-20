import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, sampleModules } from "@/ipc/fake";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => mockColorScheme(false));

const row = (title: string) => {
  const el = screen.getByText(title).closest(".ml-row");
  if (!el) throw new Error(`no row for ${title}`);
  return within(el as HTMLElement);
};

describe("Library", () => {
  it("lists every module with kind, language and licence", async () => {
    renderApp(createFakeApi(), "/library");
    await screen.findByText("Berean Standard Bible");
    expect(screen.getAllByText(/^Bible · English · Public Domain$/)).toHaveLength(2);
    expect(screen.getByText(/^Lexicon · Greek · Public Domain/)).toBeInTheDocument();
    expect(screen.getByText(/^Lexicon · Hebrew · Public Domain/)).toBeInTheDocument();
  });

  it("marks included and required modules", async () => {
    renderApp(createFakeApi(), "/library");
    await screen.findByText("Berean Standard Bible");
    expect(row("Berean Standard Bible").getByText("Included")).toBeInTheDocument();
    expect(row("Berean Standard Bible").queryByText("Required")).toBeNull();
    expect(row("King James Version").queryByText("Included")).toBeNull();
    expect(row("Strong's Greek Dictionary").getByText("Required")).toBeInTheDocument();
  });

  it("disables Remove for a lexicon and gives the reason", async () => {
    renderApp(createFakeApi(), "/library");
    await screen.findByText("Berean Standard Bible");
    const r = row("Strong's Greek Dictionary");
    expect(r.getByRole("button", { name: /Remove/ })).toBeDisabled();
    expect(r.getByText(/Required by the app/)).toBeInTheDocument();
  });

  it("removes a Bible after confirming, and keeps the last one", async () => {
    const api = createFakeApi({
      modules: sampleModules()
        .filter((m) => m.id !== "KJV")
        .concat(sampleModules().filter((m) => m.id === "KJV")),
    });
    renderApp(api, "/library");
    await screen.findByText("Berean Standard Bible");

    await userEvent.click(
      row("King James Version").getByRole("button", { name: "Remove King James Version" }),
    );
    const dialog = screen.getByRole("dialog", { name: "Remove King James Version?" });
    await userEvent.click(within(dialog).getByRole("button", { name: "Remove" }));
    await waitFor(() => expect(screen.queryByText("King James Version")).toBeNull());

    // Only the BSB is left: its Remove is disabled with the reason.
    const bsb = row("Berean Standard Bible");
    expect(bsb.getByRole("button", { name: /Remove/ })).toBeDisabled();
    expect(bsb.getByText(/The app needs at least one Bible/)).toBeInTheDocument();
  });

  it("changes nothing when the dialog is cancelled or closed with Escape", async () => {
    const api = createFakeApi();
    renderApp(api, "/library");
    await screen.findByText("Berean Standard Bible");
    await userEvent.click(row("King James Version").getByRole("button", { name: /Remove/ }));
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    await userEvent.click(row("King James Version").getByRole("button", { name: /Remove/ }));
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(api.state.modules).toHaveLength(4);
  });

  it("keeps the Import button disabled until importing exists", async () => {
    renderApp(createFakeApi(), "/library");
    expect(await screen.findByRole("button", { name: "Choose file…" })).toBeDisabled();
  });

  it("says so when the library cannot be read", async () => {
    const api = createFakeApi();
    api.listModules = async () => {
      throw { code: "module", message: "The module library cannot be read." };
    };
    renderApp(api, "/library");
    expect(await screen.findByText("The library could not be read")).toBeInTheDocument();
    expect(screen.getByText("The module library cannot be read.")).toBeInTheDocument();
  });

  it("shows the progress of the first-start installation", async () => {
    const api = createFakeApi({ modules: [] });
    api.onInstallProgress = async (listener) => {
      setTimeout(() => listener({ module: "BSB", index: 1, total: 3 }), 0);
      return () => {};
    };
    renderApp(api, "/library");
    expect(
      await screen.findByText(/Adding the modules that come with the app: BSB \(1 of 3\)/),
    ).toBeInTheDocument();
  });
});
