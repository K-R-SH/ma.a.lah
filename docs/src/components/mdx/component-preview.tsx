const basePath = process.env.NEXT_PUBLIC_BASE_PATH ?? "";

/**
 * Shows a design system component running live, in the light and the dark theme.
 * The pages live in public/design/ds and run the real component bundle.
 */
export function ComponentPreview({
  name,
  height = 140,
}: {
  name: string;
  height?: number;
}) {
  return (
    <div className="not-prose my-4 grid gap-3">
      {(["light", "dark"] as const).map((theme) => (
        <iframe
          key={theme}
          title={`${name}, ${theme} theme`}
          src={`${basePath}/design/ds/${name}-${theme}.html`}
          loading="lazy"
          style={{ height: height + 16 }}
          className="w-full rounded-lg border bg-white"
        />
      ))}
    </div>
  );
}
