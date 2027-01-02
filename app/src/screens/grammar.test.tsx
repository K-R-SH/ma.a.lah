import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createFakeApi } from "@/ipc/fake";
import { violations } from "@/test/axe";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const on = { settings: { studyMarks: true, grammarMarks: true } };
const key = () => screen.queryByRole("region", { name: "Grammar key" });
const verb = (container: HTMLElement) => container.querySelector<HTMLElement>(".ml-sw[data-line]");

describe("Reader: grammar lines", () => {
  it("draws the verb's line and explains it in the key", async () => {
    const { container } = renderApp(createFakeApi(on), "/read/BSB/John/3");
    const legend = await screen.findByRole("region", { name: "Grammar key" });
    expect(verb(container)?.getAttribute("data-line")).toBe("arrow");
    expect(verb(container)?.getAttribute("data-ink")).toBe("ink");
    const lines = within(legend).getByRole("list", { name: "Line" });
    expect(within(lines).getByText("Was doing")).toBeInTheDocument();
    const colours = within(legend).getByRole("list", { name: "Colour" });
    expect(within(colours).getByText("Command")).toBeInTheDocument();
    expect(await violations(container)).toEqual([]);
  });

  it("turns Study marks on with the Grammar button, and keeps the choice", async () => {
    const api = createFakeApi();
    const { container } = renderApp(api, "/read/BSB/John/3");
    const button = await screen.findByRole("button", { name: "Grammar" });
    expect(key()).toBeNull();
    await userEvent.click(button);
    await screen.findByRole("region", { name: "Grammar key" });
    expect(api.state.settings).toMatchObject({ studyMarks: true, grammarMarks: true });
    await userEvent.click(screen.getByRole("button", { name: "Grammar" }));
    await waitFor(() => expect(key()).toBeNull());
    expect(verb(container)).toBeNull();
    expect(api.state.settings.studyMarks).toBe(true);
  });

  it("draws nothing with Study marks off", async () => {
    const api = createFakeApi({ settings: { grammarMarks: true } });
    const { container } = renderApp(api, "/read/BSB/John/3");
    await screen.findByRole("button", { name: "Grammar" });
    await screen.findByText(/Nicodemus asked/);
    expect(key()).toBeNull();
    expect(verb(container)).toBeNull();
  });

  it("dims the button where the chapter has no verbs", async () => {
    renderApp(createFakeApi(on), "/read/BSB/Rom/8");
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Grammar" })).toHaveAttribute(
        "aria-disabled",
        "true",
      ),
    );
    expect(key()).toBeNull();
  });
});

describe("Parallel: grammar lines", () => {
  it("shows one key for the panes", async () => {
    const { container } = renderApp(createFakeApi(on), "/read/BSB/John/3?with=KJV");
    await screen.findByRole("region", { name: "Grammar key" });
    expect(screen.getAllByRole("region", { name: "Grammar key" })).toHaveLength(1);
    await waitFor(() => expect(verb(container)).not.toBeNull());
  });

  it("drops the key and dims the button while differences hide the lines", async () => {
    renderApp(createFakeApi(on), "/read/BSB/John/3?with=KJV&diff=1");
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "Grammar" })).toHaveAttribute(
        "aria-disabled",
        "true",
      ),
    );
    expect(key()).toBeNull();
  });
});

describe("Settings: grammar preview", () => {
  it("colours the preview's verb by the swatch of its mood", async () => {
    const { container } = renderApp(createFakeApi(on), "/settings");
    await screen.findByRole("region", { name: "Preview" });
    expect(verb(container)?.getAttribute("data-ink")).toBe("orange");
  });
});
