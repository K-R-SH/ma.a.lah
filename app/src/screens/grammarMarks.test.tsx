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

async function openFromKey(api = createFakeApi(on)) {
  const view = renderApp(api, "/read/BSB/John/3");
  const key = await screen.findByRole("region", { name: "Grammar key" });
  await userEvent.click(within(key).getByRole("button", { name: "Change marks" }));
  const dialog = await screen.findByRole("dialog", { name: "Grammar marks" });
  return { ...view, api, dialog };
}

const choose = async (dialog: HTMLElement, select: string, option: string) => {
  await userEvent.click(within(dialog).getByRole("combobox", { name: select }));
  await userEvent.click(await screen.findByRole("option", { name: option }));
};

const verb = () => document.querySelector(".ml-sw[data-line]");

describe("the Grammar marks screen", () => {
  it("opens from the key, and the text follows a change", async () => {
    const { api, dialog } = await openFromKey();
    expect(await violations(dialog)).toEqual([]);
    await choose(dialog, "Greek tense Was doing, line", "Dots");
    await waitFor(() => expect(verb()?.getAttribute("data-line")).toBe("dots"));
    expect(api.state.settings.grammarStyle.tenses.imperfect).toEqual({ shape: "dots" });
    await userEvent.click(
      within(dialog).getByRole("switch", { name: "Mark Greek mood Statement" }),
    );
    await waitFor(() => expect(verb()).toBeNull());
  });

  it("takes a swatch for a mood", async () => {
    const { api, dialog } = await openFromKey();
    await userEvent.click(
      within(dialog).getByRole("button", { name: "Greek mood Statement, colour Ink" }),
    );
    await userEvent.click(await screen.findByRole("button", { name: "Teal" }));
    await waitFor(() => expect(verb()?.getAttribute("data-ink")).toBe("teal"));
    expect(api.state.settings.grammarStyle.moods.indicative).toEqual({ colour: "teal" });
  });

  it("picks a ready-made set, saves the marks by name, resets and brings them back", async () => {
    const { api, dialog } = await openFromKey();
    await choose(dialog, "Set of marks", "Tense");
    await waitFor(() => expect(verb()?.getAttribute("data-line")).toBe("back_arrow"));
    await userEvent.click(within(dialog).getByRole("switch", { name: "Swap tense and mood" }));
    await userEvent.type(within(dialog).getByLabelText("Save these marks as"), "Mine");
    await userEvent.click(within(dialog).getByRole("button", { name: "Save" }));
    await userEvent.click(within(dialog).getByRole("button", { name: "Reset to default" }));
    await waitFor(() => expect(verb()?.getAttribute("data-line")).toBe("arrow"));
    await choose(dialog, "Set of marks", "Mine");
    await waitFor(() => expect(api.state.settings.grammarStyle.swap).toBe(true));
    await userEvent.click(within(dialog).getByRole("button", { name: "Remove this set" }));
    await waitFor(() => expect(api.state.settings.grammarSets).toEqual({}));
  });

  it("does not save over a ready-made set", async () => {
    const { dialog } = await openFromKey();
    await userEvent.type(within(dialog).getByLabelText("Save these marks as"), "tense");
    expect(within(dialog).getByRole("alert")).toHaveTextContent("A ready-made set has this name");
    expect(within(dialog).getByRole("button", { name: "Save" })).toBeDisabled();
  });

  it("opens from Settings and closes with Escape", async () => {
    renderApp(createFakeApi(on), "/settings");
    const opener = await screen.findByRole("button", { name: "Change marks" });
    await userEvent.click(opener);
    await screen.findByRole("dialog", { name: "Grammar marks" });
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});
