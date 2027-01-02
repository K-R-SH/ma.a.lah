import { render } from "@testing-library/react";
import { ParallelGrid } from "@/components/reader/ParallelGrid";
import { createFakeApi, defaultSettings, sampleModules } from "@/ipc/fake";
import type { Cell } from "@/ipc/types";

const settings = { ...defaultSettings, studyMarks: true };

describe("ParallelGrid", () => {
  it("draws Psalm 119 in four versions with Study marks on within the render limit", async () => {
    const [bsb, kjv] = sampleModules();
    if (!bsb || !kjv) throw new Error("the sample has no two Bibles");
    const api = createFakeApi({
      modules: [
        ...sampleModules(),
        { ...kjv, id: "WEB", description: "World English Bible" },
        { ...kjv, id: "ASV", description: "American Standard Version" },
      ],
    });
    const data = await api.getParallel(["BSB", "KJV", "WEB", "ASV"], "Ps", 119);
    const words = JSON.stringify(data).split('"type":"word"').length - 1;
    expect(words).toBeGreaterThan(10_000); // four times the weight of the real chapter
    // Best of three, as for one version (chapterView.test.tsx). That test holds a chapter to 300 ms;
    // four versions are four times the words (314 ms measured in jsdom), so the limit here is more than twice
    // that (800 ms, as coverage doubles it), and 3 s on a shared CI runner, where 2.1 s has been seen
    // with coverage on. The 300 ms target itself is checked in a real browser by hand (see the
    // rendering page of the docs); jsdom is slower than a browser.
    // biome-ignore lint/complexity/useLiteralKeys: strict TypeScript only allows env keys by index
    const limit = process.env["CI"] ? 3000 : 800;
    const times: number[] = [];
    let container = document.body;
    for (let i = 0; i < 3; i++) {
      const started = performance.now();
      const shown = render(
        <ParallelGrid
          data={data}
          count={4}
          settings={settings}
          marked={null}
          faded={false}
          onPane={() => {}}
          add={{ reason: "Six versions is the most.", onClick: () => {} }}
          words={{ selected: null, onPick: () => {}, onClose: () => {} }}
        />,
      );
      times.push(performance.now() - started);
      container = shown.container;
      if (i < 2) shown.unmount();
    }
    const ms = Math.min(...times);
    const elements = container.querySelectorAll("*").length;
    process.stdout.write(
      `Psalm 119 in four versions, Study marks on: ${words} words, ${elements} elements, ${times.map((t) => t.toFixed(0)).join("/")} ms\n`,
    );
    expect(container.querySelectorAll("[data-strongs]").length).toBe(words);
    expect(ms).toBeLessThan(limit);
    // Three draws of 13,000 elements can pass the 5 s a test gets by default on a busy runner
    // (the check failed that way twice in CI); the limit above is what is being held, not this.
  }, 30_000);

  it("leaves out a row that holds only a hidden heading", async () => {
    const api = createFakeApi();
    const data = await api.getParallel(["BSB", "KJV"], "John", 3);
    const heading: Cell = {
      kind: "text",
      verses: [0],
      book: "John",
      chapters: [3],
      reference: "John 3",
      span: 1,
      blocks: [
        {
          type: "heading",
          canonical: false,
          children: [{ type: "text", text: "A heading of its own", marks: [] }],
        },
      ],
    };
    const rows = [{ label: "", cells: [heading, { kind: "empty" as const }] }, ...data.rows];
    const grid = (headings: boolean) => (
      <ParallelGrid
        data={{ ...data, rows }}
        count={2}
        settings={{ ...settings, headings }}
        marked={null}
        faded={false}
        onPane={() => {}}
        add={{ reason: null, onClick: () => {} }}
        words={{ selected: null, onPick: () => {}, onClose: () => {} }}
      />
    );
    const shown = render(grid(true));
    const drawn = () => shown.container.querySelectorAll('[data-row="1"]').length;
    expect(drawn()).toBe(2);
    shown.rerender(grid(false));
    expect(drawn()).toBe(0);
    expect(shown.container.querySelectorAll('[data-row="2"]').length).toBeGreaterThan(0);
  });
});
