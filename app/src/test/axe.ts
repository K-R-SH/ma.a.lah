import axe from "axe-core";

/**
 * Check a piece of the page with axe. jsdom has no layout, so this covers names, roles, labels
 * and structure; colour contrast and sizes are checked in a real browser (see the docs).
 */
export async function violations(container: Element): Promise<string[]> {
  const result = await axe.run(container, {
    rules: {
      "color-contrast": { enabled: false },
      region: { enabled: false },
      // The rail and the tab bar are both in the page; CSS shows one of them at a time.
      "landmark-unique": { enabled: false },
    },
  });
  return result.violations.map(
    (v) => `${v.id}: ${v.help} (${v.nodes.map((n) => n.target).join(", ")})`,
  );
}
