import { defineConfig } from 'fumadocs-mdx/config';
import { remarkMdxMermaid } from 'fumadocs-core/mdx-plugins';

export default defineConfig({
  mdxOptions: {
    // turns ```mermaid code fences into <Mermaid chart="..." />
    remarkPlugins: [remarkMdxMermaid],
  },
});
