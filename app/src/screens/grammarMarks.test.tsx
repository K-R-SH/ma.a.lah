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

const button = (scope: HTMLElement, name: string | RegExp) =>
  within(scope).getByRole("button", { name });

const verb = () => document.querySelector("main .ml-sw[data-line]");

describe("the Grammar marks screen", () => {
  it("opens from the key, and the text follows a change", async () => {
    const { api, dialog } = await openFromKey();
    expect(await violations(dialog)).toEqual([]);
    await userEvent.click(button(dialog, "Imperfect line: Arrow"));
    const shapes = await screen.findByRole("dialog", { name: "Line for Imperfect" });
    await userEvent.click(button(shapes, "Dots"));
    await waitFor(() => expect(verb()?.getAttribute("data-line")).toBe("dots"));
    expect(api.state.settings.grammarStyle.tenses.imperfect).toEqual({ shape: "dots" });
    await userEvent.click(within(dialog).getByRole("switch", { name: "Mark Indicative" }));
    await waitFor(() => expect(verb()).toBeNull());
  });

  it("takes a swatch or a custom colour for a mood", async () => {
    const { api, dialog } = await openFromKey();
    await userEvent.click(button(dialog, "Indicative colour: Ink"));
    let colours = await screen.findByRole("dialog", { name: "Colour for Indicative" });
    await userEvent.click(button(colours, "Teal"));
    await waitFor(() => expect(verb()?.getAttribute("data-ink")).toBe("teal"));
    expect(api.state.settings.grammarStyle.moods.indicative).toEqual({ colour: "teal" });
    await userEvent.click(button(dialog, "Indicative colour: Teal"));
    colours = await screen.findByRole("dialog", { name: "Colour for Indicative" });
    await userEvent.click(button(colours, "Custom colour…"));
    const hex = within(colours).getByRole("textbox");
    await userEvent.clear(hex);
    await userEvent.type(hex, "#123456{Enter}");
    await userEvent.click(button(colours, "Use colour"));
    await waitFor(() =>
      expect(api.state.settings.grammarStyle.moods.indicative).toEqual({ colour: "#123456" }),
    );
  });

  it("keeps a tint's two themes when the custom view changes nothing", async () => {
    const { api, dialog } = await openFromKey();
    await userEvent.click(button(dialog, "Voice and swap…"));
    await userEvent.click(button(dialog, "Passive tint colour: Peach"));
    const colours = await screen.findByRole("dialog", { name: "Colour for Passive tint" });
    await userEvent.click(button(colours, "Custom colour…"));
    await userEvent.click(button(colours, "Use colour"));
    await waitFor(() => expect(api.state.settings.grammarStyle.passiveTint.colour).toBe("passive"));
  });

  it("names no colours in the key when no verb has a line", async () => {
    const { dialog } = await openFromKey();
    await choose(dialog, "Set of marks", "Gender and number");
    await userEvent.click(button(dialog, "Done"));
    const key = screen.getByRole("region", { name: "Grammar key" });
    await waitFor(() => expect(within(key).queryByText("Command")).toBeNull());
  });

  it("tints a voice and colours nouns", async () => {
    const { api, dialog } = await openFromKey();
    await userEvent.click(button(dialog, "Voice and swap…"));
    await userEvent.click(within(dialog).getByRole("switch", { name: "Passive tint" }));
    await waitFor(() => expect(api.state.settings.grammarStyle.passiveTint).toEqual({ on: true }));
    await userEvent.click(button(dialog, "Nouns"));
    await userEvent.click(within(dialog).getByRole("switch", { name: "Colour nouns by gender" }));
    await choose(dialog, "Plural nouns", "Normal");
    await waitFor(() => expect(api.state.settings.grammarStyle.plural).toBe("normal"));
  });

  it("picks a ready-made set, saves the marks by name, resets and brings them back", async () => {
    const { api, dialog } = await openFromKey();
    await choose(dialog, "Set of marks", "Tense");
    await waitFor(() => expect(verb()?.getAttribute("data-line")).toBe("back_arrow"));
    await userEvent.click(button(dialog, "Voice and swap…"));
    await userEvent.click(
      within(dialog).getByRole("switch", { name: "Colour shows tense, line shows mood" }),
    );
    await userEvent.click(button(dialog, "Save as"));
    const save = await screen.findByRole("dialog", { name: "Save these marks" });
    await userEvent.type(within(save).getByLabelText("Name"), "tense");
    expect(within(save).getByRole("alert")).toHaveTextContent("A ready-made set has this name");
    expect(button(save, "Save")).toBeDisabled();
    await userEvent.clear(within(save).getByLabelText("Name"));
    await userEvent.type(within(save).getByLabelText("Name"), "Mine");
    await userEvent.click(button(save, "Save"));
    await userEvent.click(button(dialog, "Reset to default"));
    await waitFor(() => expect(verb()?.getAttribute("data-line")).toBe("arrow"));
    await choose(dialog, "Set of marks", "Mine");
    await waitFor(() => expect(api.state.settings.grammarStyle.swap).toBe(true));
    await choose(dialog, "Set of marks", "Delete a saved set…");
    const remove = await screen.findByRole("dialog", { name: "Delete a saved set" });
    await userEvent.click(button(remove, "Delete Mine"));
    await waitFor(() => expect(api.state.settings.grammarSets).toEqual({}));
  });

  it("opens from Settings and closes with Escape", async () => {
    renderApp(createFakeApi(on), "/settings");
    const opener = await screen.findByRole("button", { name: /Grammar marks/ });
    await userEvent.click(opener);
    await screen.findByRole("dialog", { name: "Grammar marks" });
    await userEvent.keyboard("{Escape}");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});
