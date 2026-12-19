import { createMDX } from "fumadocs-mdx/next";

const withMDX = createMDX();

// Set NEXT_PUBLIC_BASE_PATH (e.g. "/ma.a.lah") when deploying under a sub-path, such as GitHub Pages.
const basePath = process.env.NEXT_PUBLIC_BASE_PATH || "";

/** @type {import('next').NextConfig} */
const config = {
  output: "export",
  reactStrictMode: true,
  basePath,
  // Static export has no image optimiser, so images are served as they are.
  images: { unoptimized: true },
  trailingSlash: true,
};

export default withMDX(config);
