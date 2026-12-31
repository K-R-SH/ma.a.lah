import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Link, useNavigate } from "react-router-dom";
import { IpcError } from "@/ipc/api";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const heading = () =>
  screen.findByRole("heading", { level: 1, name: "Verses related to John 3:3" });

function Back() {
  const navigate = useNavigate();
  return (
    <button type="button" onClick={() => navigate(-1)}>
      test back
    </button>
  );
}

describe("Related verses", () => {
  it("opens from the verse number, by meaning first, with vocabulary to choose", async () => {
    renderApp(createFakeApi(), "/read/BSB/John/3");
    await userEvent.click(await screen.findByRole("button", { name: /^3$|verse 3/i }));
    await userEvent.click(await screen.findByRole("menuitem", { name: "Related verses" }));
    await heading();
    const list = await screen.findByRole("list", { name: "Results" });
    expect(within(list).getByRole("link", { name: "John 3:7" })).toBeInTheDocument();
    expect(within(list).queryByRole("link", { name: "John 3:3" })).toBeNull();
    await userEvent.click(await screen.findByRole("tab", { name: "Vocabulary" }));
    expect(await screen.findByRole("link", { name: "John 1:13" })).toBeInTheDocument();
    expect(await violations(document.body)).toEqual([]);
  });

  it("offers meaning only for a Bible without Strong's numbers", async () => {
    renderApp(createFakeApi({ noStrongs: ["BSB"] }), "/search?related=John.3.3&in=BSB");
    await heading();
    await screen.findByRole("list", { name: "Results" });
    expect(screen.queryByRole("tab", { name: "Vocabulary" })).toBeNull();
  });

  it("waits for the index before the vocabulary list", async () => {
    renderApp(
      createFakeApi({ unindexed: ["BSB"] }),
      "/search?related=John.3.3&in=BSB&by=vocabulary",
    );
    await heading();
    expect(await screen.findByText("Building the search index for the BSB…")).toBeInTheDocument();
  });

  it("returns to where the list was scrolled after a verse is opened", async () => {
    const list = () => screen.findByRole("list", { name: "Results" });
    renderApp(createFakeApi(), "/search?related=Ps.119.1&in=BSB&by=vocabulary", <Back />);
    await list();
    const main = document.getElementById("main") as HTMLElement;
    main.scrollTop = 2500;
    main.dispatchEvent(new Event("scroll"));
    await userEvent.click(screen.getByRole("link", { name: "Psalms 119:30" }));
    await waitFor(() => expect(screen.queryByRole("list", { name: "Results" })).toBeNull());
    // The reader has its own place in the same box.
    main.scrollTop = 700;
    main.dispatchEvent(new Event("scroll"));
    await userEvent.click(screen.getByRole("button", { name: "test back" }));
    await list();
    await waitFor(() => expect(main.scrollTop).toBe(2500));
  });

  it("says why Vocabulary is not there when the words cannot be listed", async () => {
    const api = createFakeApi();
    api.getVerseWords = async () => {
      throw new IpcError("unknown", "No space left on device");
    };
    renderApp(api, "/search?related=John.3.3&in=BSB");
    expect(await screen.findByText(/No space left on device/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Try again" })).toBeInTheDocument();
  });

  it("keeps each related list's place when one leads to another", async () => {
    const list = () => screen.findByRole("list", { name: "Results" });
    const heading = (name: string) => screen.findByRole("heading", { level: 1, name });
    const gone = () =>
      waitFor(() => expect(screen.queryByRole("list", { name: "Results" })).toBeNull());
    renderApp(
      createFakeApi(),
      "/search?related=Ps.119.1&in=BSB&by=vocabulary",
      <>
        <Back />
        {/* What "Related verses" in the menu of another verse does. */}
        <Link to="/search?related=Ps.119.2&in=BSB&by=vocabulary">test other verse</Link>
      </>,
    );
    await list();
    const main = document.getElementById("main") as HTMLElement;
    const scroll = (top: number) => {
      main.scrollTop = top;
      main.dispatchEvent(new Event("scroll"));
    };
    const back = () => userEvent.click(screen.getByRole("button", { name: "test back" }));
    scroll(2500);
    await userEvent.click(screen.getByRole("link", { name: "Psalms 119:30" }));
    await gone();
    scroll(700);
    await userEvent.click(screen.getByRole("link", { name: "test other verse" }));
    await heading("Verses related to Psalms 119:2");
    await list();
    await back();
    await gone();
    scroll(700);
    await back();
    await heading("Verses related to Psalms 119:1");
    await list();
    await waitFor(() => expect(main.scrollTop).toBe(2500));
  });

  it("keeps the focus on the screen after Try again fails again", async () => {
    const api = createFakeApi();
    api.getVerseWords = async () => {
      await new Promise((done) => setTimeout(done, 30));
      throw new IpcError("unknown", "No space left on device");
    };
    renderApp(api, "/search?related=John.3.3&in=BSB");
    (await screen.findByRole("button", { name: "Try again" })).focus();
    await userEvent.keyboard("{Enter}");
    await screen.findByRole("button", { name: "Try again" });
    expect(screen.getByRole("tab", { name: "Meaning" })).toHaveFocus();
  });
});
