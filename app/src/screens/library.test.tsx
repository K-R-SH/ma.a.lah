import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi, sampleModules } from "@/ipc/fake";
import { mockColorScheme, renderApp } from "@/test/render";
import { languageName } from "./Library";

beforeEach(() => mockColorScheme(false));

const row = (title: string) => {
  const el = screen.getByText(title).closest(".ml-row");
  if (!el) throw new Error(`no row for ${title}`);
  return within(el as HTMLElement);
};

// jsdom has no layout. A toast that hears a click asks what is under the pointer. Only here: with
// an answer to that, axe judges an open dialog as if it could see it.
document.elementFromPoint = () => null;

describe("Library", () => {
  it("lists every module with kind, language and licence", async () => {
    renderApp(createFakeApi(), "/library");
    await screen.findByText("Berean Standard Bible");
    expect(screen.getAllByText(/^Bible · English · Public Domain$/)).toHaveLength(2);
    expect(screen.getByText(/^Lexicon · Greek · Public Domain/)).toBeInTheDocument();
    expect(screen.getByText(/^Lexicon · Hebrew · Public Domain/)).toBeInTheDocument();
  });

  it("groups the modules by kind, leaving out empty groups", async () => {
    const [bsb] = sampleModules();
    if (!bsb) throw new Error("no sample module");
    const tsk = { ...bsb, id: "TSK", description: "Treasury", kind: "commentary" as const };
    renderApp(createFakeApi({ modules: [...sampleModules(), tsk] }), "/library");
    await screen.findByText("Berean Standard Bible");
    const groups = screen.getAllByRole("heading", { level: 3 }).map((h) => h.textContent);
    expect(groups).toEqual(["Bibles", "Commentaries", "Lexicons"]);
    expect(screen.queryByRole("region", { name: "Other" })).toBeNull();
    const lexicons = within(screen.getByRole("region", { name: "Lexicons" }));
    expect(lexicons.getByText("Strong's Greek Dictionary")).toBeInTheDocument();
    expect(lexicons.queryByText("King James Version")).toBeNull();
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

  it("does not show a removed Bible again from the Read tab", async () => {
    const user = userEvent.setup();
    renderApp(createFakeApi(), "/read/KJV/John/3");
    await screen.findByRole("button", { name: "Version KJV. Change version" });
    const tab = (name: string) => screen.getAllByRole("link", { name })[0] as HTMLElement;
    await user.click(tab("Library"));
    await screen.findByText("King James Version");
    await user.click(
      row("King James Version").getByRole("button", { name: "Remove King James Version" }),
    );
    const dialog = screen.getByRole("dialog", { name: "Remove King James Version?" });
    await user.click(within(dialog).getByRole("button", { name: "Remove" }));
    await waitFor(() => expect(screen.queryByText("King James Version")).toBeNull());
    await user.click(tab("Read"));
    await screen.findByRole("button", { name: "Version BSB. Change version" });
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

  describe("import", () => {
    it("adds the modules from a zip file the user chooses", async () => {
      const api = createFakeApi();
      renderApp(api, "/library");
      await screen.findByText("Berean Standard Bible");
      await userEvent.click(screen.getByRole("button", { name: "Choose zip file…" }));
      expect(await screen.findByText("Added ASV")).toBeInTheDocument();
      expect(await screen.findByText("American Standard Version")).toBeInTheDocument();
      expect(api.state.asked).toEqual(["zip"]);
      await userEvent.click(screen.getByRole("button", { name: /^Dismiss/ }));
      await waitFor(() => expect(screen.queryByText("Added ASV")).toBeNull());
    });

    it("asks for a folder with the second button", async () => {
      const api = createFakeApi();
      renderApp(api, "/library");
      await userEvent.click(await screen.findByRole("button", { name: "Choose folder…" }));
      await screen.findByText("Added ASV");
      expect(api.state.asked).toEqual(["folder"]);
    });

    it("shows nothing when the user cancels the dialog", async () => {
      const api = createFakeApi();
      api.state.importNext = { cancel: true };
      renderApp(api, "/library");
      await userEvent.click(await screen.findByRole("button", { name: "Choose zip file…" }));
      await waitFor(() => expect(api.state.asked).toEqual(["zip"]));
      expect(screen.queryByRole("alert")).toBeNull();
      expect(screen.queryByText(/Added|Nothing was added/)).toBeNull();
      expect(screen.getByRole("button", { name: "Choose zip file…" })).toBeEnabled();
    });

    it("says what was skipped and why", async () => {
      const api = createFakeApi();
      api.state.importNext = {
        add: sampleModules().filter((m) => m.id === "KJV"),
      };
      renderApp(api, "/library");
      await userEvent.click(await screen.findByRole("button", { name: "Choose zip file…" }));
      expect(await screen.findByText("Nothing was added to the library")).toBeInTheDocument();
      expect(screen.getByText("Skipped: KJV is already installed.")).toBeInTheDocument();
    });

    it("explains a failure and says the library is unchanged", async () => {
      const api = createFakeApi();
      api.state.importNext = {
        fail: { code: "bad_archive", message: "pack.zip is not a zip file the app can read." },
      };
      renderApp(api, "/library");
      await userEvent.click(await screen.findByRole("button", { name: "Choose zip file…" }));
      const alert = await screen.findByRole("alert");
      expect(alert).toHaveTextContent("Nothing was imported, and the library is unchanged");
      expect(alert).toHaveTextContent("pack.zip is not a zip file the app can read.");
      expect(api.state.modules).toHaveLength(4);
    });

    it("shows progress while it runs and keeps both buttons off", async () => {
      const api = createFakeApi();
      let release = () => {};
      api.state.importNext = {
        hold: new Promise<void>((r) => {
          release = r;
        }),
        progress: [{ stage: "reading", done: 3, total: 10 }],
      };
      renderApp(api, "/library");
      await screen.findByText("Berean Standard Bible");
      await userEvent.click(screen.getByRole("button", { name: "Choose zip file…" }));
      expect(await screen.findByText("Reading files: 3 of 10")).toBeInTheDocument();
      expect(screen.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "30");
      expect(screen.getByRole("button", { name: "Choose zip file…" })).toBeDisabled();
      expect(screen.getByRole("button", { name: "Choose folder…" })).toBeDisabled();
      release();
      expect(await screen.findByText("Added ASV")).toBeInTheDocument();
      expect(screen.queryByRole("progressbar")).toBeNull();
    });

    it("marks a module that needs a key", async () => {
      const kjv = sampleModules().find((m) => m.id === "KJV");
      if (!kjv) throw new Error("no sample KJV");
      const locked = { ...kjv, id: "Locked", description: "A locked Bible", needsKey: true };
      renderApp(createFakeApi({ modules: [...sampleModules(), locked] }), "/library");
      await screen.findByText("A locked Bible");
      expect(row("A locked Bible").getByText("Needs a key")).toBeInTheDocument();
      expect(screen.getByText(/Needs a key to be read/)).toBeInTheDocument();
    });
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

describe("languageName", () => {
  it("names the Hebrew of OSHB", () => {
    expect(languageName("hbo")).toBe("Hebrew");
  });
});
