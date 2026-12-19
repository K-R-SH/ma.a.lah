import { remarkMdxMermaid } from "fumadocs-core/mdx-plugins";
import { defineConfig } from "fumadocs-mdx/config";

export default defineConfig({
  mdxOptions: {
    // turns ```mermaid code fences into <Mermaid chart="..." />
    remarkPlugins: [remarkMdxMermaid],
  },
});
