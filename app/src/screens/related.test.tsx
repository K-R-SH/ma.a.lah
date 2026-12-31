import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const heading = () =>
  screen.findByRole("heading", { level: 1, name: "Verses related to John 3:3" });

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
});
