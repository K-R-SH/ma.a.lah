// Copies the OpenSpec markdown from ../openspec into content/docs/openspec as MDX,
// so Fumadocs can show it. The files in openspec/ stay the single source of truth, and the
// output folder is git-ignored. Runs before `dev` and `build`.
import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const docsRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
const srcRoot = join(docsRoot, "..", "openspec");
const outRoot = join(docsRoot, "content", "docs", "openspec");

rmSync(outRoot, { recursive: true, force: true });
if (!existsSync(srcRoot)) {
  console.log("sync-openspec: no openspec/ folder, nothing to do");
  process.exit(0);
}

const isDir = (p) => existsSync(p) && statSync(p).isDirectory();
const list = (p) => (isDir(p) ? readdirSync(p).sort() : []);
const read = (p) => readFileSync(p, "utf8");

function write(rel, content) {
  const target = join(outRoot, rel);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, content);
}

const meta = (rel, title, pages) =>
  write(
    join(rel, "meta.json"),
    `${JSON.stringify(pages ? { title, pages } : { title }, null, 2)}\n`,
  );

// MDX treats <, { and } as syntax. Escape them outside code, and drop HTML comments.
function toMdx(markdown) {
  const text = markdown.replace(/\r\n/g, "\n");
  const out = [];
  let inFence = false;
  let inComment = false;
  for (const line of text.split("\n")) {
    if (!inComment && /^\s*(```|~~~)/.test(line)) {
      inFence = !inFence;
      out.push(line);
      continue;
    }
    if (inFence) {
      out.push(line);
      continue;
    }
    let rest = line;
    let kept = "";
    while (rest.length > 0) {
      if (inComment) {
        const end = rest.indexOf("-->");
        if (end === -1) {
          rest = "";
        } else {
          inComment = false;
          rest = rest.slice(end + 3);
        }
      } else {
        const start = rest.indexOf("<!--");
        if (start === -1) {
          kept += rest;
          rest = "";
        } else {
          kept += rest.slice(0, start);
          inComment = true;
          rest = rest.slice(start + 4);
        }
      }
    }
    if (kept.trim() === "" && line.trim() !== "") continue; // line was only a comment
    out.push(
      kept
        .split("`")
        .map((part, i) =>
          i % 2 === 1
            ? part
            : part
                .replace(/</g, "&lt;")
                .replace(/\{/g, "&#123;")
                .replace(/\}/g, "&#125;"),
        )
        .join("`"),
    );
  }
  return out.join("\n");
}

// Remove HTML comments. One pass can leave a new comment behind (`<!<!-- x -->-- y -->` becomes
// `<!-- y -->`), so it repeats until the text stops changing.
function stripComments(text) {
  let previous;
  let result = text;
  do {
    previous = result;
    result = result.replace(/<!--[\s\S]*?-->/g, "");
  } while (result !== previous);
  return result;
}

function section(markdown, heading) {
  const m = markdown.match(
    new RegExp(
      `^##\\s+${heading}\\s*\\n([\\s\\S]*?)(?=^##\\s|(?![\\s\\S]))`,
      "m",
    ),
  );
  if (!m) return "";
  const para =
    stripComments(m[1])
      .trim()
      .split(/\n\s*\n/)[0] ?? "";
  return para.replace(/\s+/g, " ").trim();
}

const q = (s) => JSON.stringify(s);

function page(rel, title, description, body) {
  const fm = ["---", `title: ${q(title)}`];
  if (description) fm.push(`description: ${q(description.slice(0, 240))}`);
  fm.push("---", "");
  write(rel, `${fm.join("\n")}\n${toMdx(body.replace(/^#\s+.*\n+/, ""))}\n`);
}

// A spec folder: <dir>/<capability>/spec.md -> <rel>/<capability>.mdx
function specs(srcDir, rel) {
  const caps = list(srcDir).filter((c) =>
    existsSync(join(srcDir, c, "spec.md")),
  );
  for (const cap of caps) {
    const body = read(join(srcDir, cap, "spec.md"));
    page(join(rel, `${cap}.mdx`), cap, section(body, "Purpose"), body);
  }
  return caps;
}

function change(dir, rel) {
  const name = dir.split("/").pop();
  const pages = [];
  for (const [file, label] of [
    ["proposal", "proposal"],
    ["design", "design"],
    ["tasks", "tasks"],
  ]) {
    const f = join(dir, `${file}.md`);
    if (!existsSync(f)) continue;
    const body = read(f);
    page(
      join(rel, `${file}.mdx`),
      label[0].toUpperCase() + label.slice(1),
      file === "proposal" ? section(body, "Why") : "",
      body,
    );
    pages.push(file);
  }
  const caps = specs(join(dir, "specs"), join(rel, "specs"));
  if (caps.length > 0) {
    meta(join(rel, "specs"), "Spec updates", caps);
    pages.push("specs");
  }
  meta(rel, name, pages);
}

// Main specs
const mainCaps = specs(join(srcRoot, "specs"), "specs");
if (mainCaps.length > 0) meta("specs", "Specs", mainCaps);

// Active and archived changes
const changesDir = join(srcRoot, "changes");
const active = list(changesDir).filter(
  (n) => n !== "archive" && isDir(join(changesDir, n)),
);
for (const n of active) change(join(changesDir, n), join("changes", n));
const archived = list(join(changesDir, "archive")).filter((n) =>
  isDir(join(changesDir, "archive", n)),
);
for (const n of archived)
  change(join(changesDir, "archive", n), join("changes", "archive", n));
if (archived.length > 0) meta(join("changes", "archive"), "Archive", archived);
meta("changes", "Changes", [
  ...active,
  ...(archived.length > 0 ? ["archive"] : []),
]);

// Section index and ordering
const link = (path, text) => `- [${text}](/docs/openspec/${path})`;
const indexBody = [
  "This section is generated from the `openspec/` folder at the repository root, which stays the source of truth. Edit the files there, not here.",
  "",
  "## Specs",
  "",
  mainCaps.length > 0
    ? mainCaps.map((c) => link(`specs/${c}`, c)).join("\n")
    : "No specs yet. Specs appear here when a change is archived.",
  "",
  "## Active changes",
  "",
  active.length > 0
    ? active.map((c) => link(`changes/${c}/proposal`, c)).join("\n")
    : "None.",
  "",
  ...(archived.length > 0
    ? [
        "## Archived changes",
        "",
        archived
          .map((c) => link(`changes/archive/${c}/proposal`, c))
          .join("\n"),
        "",
      ]
    : []),
].join("\n");
write(
  "index.mdx",
  `---\ntitle: "Specs and changes"\ndescription: "OpenSpec specs and changes, generated from the openspec folder."\n---\n\n${indexBody}\n`,
);
meta("", "Specs and changes", [
  ...(mainCaps.length > 0 ? ["specs"] : []),
  "changes",
]);

console.log(
  `sync-openspec: ${mainCaps.length} specs, ${active.length} active and ${archived.length} archived changes -> ${relative(docsRoot, outRoot)}`,
);
