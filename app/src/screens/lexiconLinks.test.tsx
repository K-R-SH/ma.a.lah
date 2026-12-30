import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useNavigate } from "react-router-dom";
import { IpcError } from "@/ipc/api";
import { createFakeApi, type FakeOptions } from "@/ipc/fake";
import type { Block, Inline } from "@/ipc/types";
import { mockColorScheme, renderApp } from "@/test/render";

beforeEach(() => {
  localStorage.clear();
  mockColorScheme(false);
});

const word: Inline = {
  type: "word",
  strongs: ["G2424"],
  lemma: [],
  morph: [],
  children: [{ type: "text", text: "Jesus", marks: [] }],
};
const chapter: FakeOptions = {
  settings: { studyMarks: true },
  chapters: {
    "BSB/John/3": {
      blocks: [
        { type: "paragraph", children: [{ type: "verse", number: 3 }, word] } satisfies Block,
      ],
    },
  },
};

function Back() {
  const navigate = useNavigate();
  return (
    <button type="button" onClick={() => navigate(-1)}>
      test back
    </button>
  );
}

const card = () => screen.getByRole("region", { name: "Word study" });

const follow = async () => {
  const api = createFakeApi(chapter);
  const convert = vi.spyOn(api, "placeFromKjv");
  const view = renderApp(api, "/read/BSB/John/3", <Back />);
  await userEvent.click(await screen.findByRole("button", { name: "Jesus" }));
  await userEvent.click(await within(card()).findByRole("button", { name: "Jhn.4:1" }));
  await within(await screen.findByRole("region", { name: "Word study" })).findByText(
    "Tapped in John 3:3: “Jesus”",
  );
  return { convert, ...view };
};

describe("Word study: verse links", () => {
  it("asks for the verse in the version's numbering and keeps the focus in the panel", async () => {
    const { convert } = await follow();
    expect(convert).toHaveBeenCalledWith(
      "BSB",
      expect.objectContaining({ book: "John", chapter: 4 }),
    );
    await vi.waitFor(() => expect(card()).toHaveFocus());
    await userEvent.keyboard("{Escape}");
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });

  it("does not bring a closed panel back with Back", async () => {
    await follow();
    await userEvent.click(within(card()).getByRole("button", { name: "Close panel" }));
    await userEvent.click(screen.getAllByRole("link", { name: "Settings" })[0] as HTMLElement);
    await userEvent.click(screen.getByRole("button", { name: "test back" }));
    await screen.findByRole("heading", { name: /John 4/ });
    expect(screen.queryByRole("region", { name: "Word study" })).toBeNull();
  });

  it("stays on the passage when the version has no verse to match", async () => {
    const api = createFakeApi(chapter);
    vi.spyOn(api, "placeFromKjv").mockRejectedValue(
      new IpcError("invalid_reference", "John 4 has no counterpart in this version."),
    );
    renderApp(api, "/read/BSB/John/3");
    await userEvent.click(await screen.findByRole("button", { name: "Jesus" }));
    await userEvent.click(await within(card()).findByRole("button", { name: "Jhn.4:1" }));
    expect(await within(card()).findByRole("status")).toHaveTextContent(
      "John 4:1 was not found in this version.",
    );
    expect(screen.getByRole("heading", { name: /John 3/ })).toBeInTheDocument();
    // Another word starts clean.
    await userEvent.click(screen.getByRole("button", { name: "Jesus" }));
    expect(within(card()).queryByText(/was not found/)).toBeNull();
  });
});
