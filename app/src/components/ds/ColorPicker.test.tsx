import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { ColorPicker } from "./ColorPicker";

describe("the custom colour view", () => {
  it("starts at a named colour the built style sheet writes in three digits", async () => {
    // `pnpm build` minifies `--gram-masculine: #000099` to `#009`.
    document.documentElement.style.setProperty("--gram-masculine", "#009");
    render(
      <ColorPicker
        label="Masculine colour"
        title="Colour for Masculine"
        value="masculine"
        swatches={[{ id: "masculine", name: "Navy" }]}
        onChange={() => {}}
      />,
    );
    await userEvent.click(screen.getByRole("button", { name: "Masculine colour: Navy" }));
    await userEvent.click(await screen.findByRole("button", { name: "Custom colour…" }));
    const hex = await screen.findByRole("textbox", { name: "Hex colour" });
    expect((hex as HTMLInputElement).value.toLowerCase()).toBe("#000099");
    // Nothing is changed yet, so nothing is warned of.
    expect(screen.getByRole("status")).toHaveTextContent("A tested colour");
  });
});
