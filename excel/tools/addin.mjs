import * as fs from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repo = resolve(excel, "..");
const read = (path) => fs.readFileSync(resolve(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  // A result row mixes numbers and note text: Cell[][] is an Excel "any" matrix.
  if (type === "Cell[][]") return { type: "any", dimensionality: "matrix" };
  if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type)) fail(`Unsupported type ${type}`);
  return { type: type.split("[")[0], dimensionality: type.includes("[") ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of fs
    .readdirSync(resolve(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([\w[\]]+)/g,
    )) {
      const lines = match[1].split("\n").map((s) => s.replace(/^\s*\* ?/, "").trim());
      const tag = lines.find((s) => s.startsWith("@customfunction "));
      if (!tag) continue;
      const id = tag.slice(16).trim();
      const header = lines.slice(
        0,
        lines.findIndex((s) => s.startsWith("@")),
      );
      const description = header.join(" ").trim();
      if (!description) fail(`${id}: missing description`);
      const docs = new Map(
        lines
          .filter((s) => s.startsWith("@param "))
          .map((s) => {
            const [, name, text] = /^@param\s+(\w+)(?:\s+(.*))?$/.exec(s) ?? [];
            if (!text) fail(`${id}: missing @param text for ${name}`);
            return [name, text];
          }),
      );
      const parameters = match[3]
        .split(",")
        .filter((s) => s.trim())
        .map((s) => {
          const [name, type] = s.trim().split(/\s*:\s*/);
          if (!docs.has(name)) fail(`${id}: missing @param text for ${name}`);
          return { name, description: docs.get(name), ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const generated = JSON.stringify(metadata(), null, 2) + "\n";
  const path = resolve(excel, "generated/functions.json");
  if (check) {
    const actual = fs.existsSync(path) ? fs.readFileSync(path, "utf8") : "";
    if (actual === generated) return;
    const wanted = generated.split("\n"),
      found = actual.split("\n");
    const line = wanted.findIndex((value, i) => value !== found[i]);
    const index = line < 0 ? wanted.length : line;
    const id = generated
      .slice(0, wanted.slice(0, index + 1).join("\n").length)
      .match(/"id": "([^"]+)"/g)
      ?.at(-1);
    fail(
      `functions.json line ${index + 1} (${id ?? "metadata"}): expected ${wanted[index] ?? "EOF"}; found ${found[index] ?? "EOF"}`,
    );
  }
  fs.mkdirSync(dirname(path), { recursive: true });
  fs.writeFileSync(path, generated);
}
// A deliberately restricted XML reader: no DTD, processing instructions or custom entities.
function xmlTags(xml) {
  const clean = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/^\s*<\?xml\s+[^?]*\?>/, "");
  const stack = [],
    tags = [];
  let cursor = 0,
    roots = 0;
  for (const match of clean.matchAll(/<([^<>]+)>/g)) {
    const text = clean.slice(cursor, match.index);
    if (text.includes("<") || (!stack.length && text.trim())) fail("Malformed XML text");
    cursor = match.index + match[0].length;
    const token = match[1];
    if (token.startsWith("/")) {
      if (stack.pop() !== token.slice(1)) fail("Malformed XML closing tag");
      continue;
    }
    const name = /^[A-Za-z_][\w:.-]*/.exec(token)?.[0];
    if (!name) fail("Malformed XML tag");
    const attributes = {},
      tail = token.slice(name.length).replace(/\/$/, "");
    let end = 0;
    for (const attr of tail.matchAll(/\s+([\w:.-]+)\s*=\s*(?:"([^"<]*)"|'([^'<]*)')/g)) {
      if (tail.slice(end, attr.index).trim() || attr[1] in attributes)
        fail("Malformed XML attribute");
      attributes[attr[1]] = attr[2] ?? attr[3];
      end = attr.index + attr[0].length;
    }
    if (tail.slice(end).trim()) fail("Malformed XML attributes");
    if (!stack.length && ++roots > 1) fail("Multiple XML roots");
    tags.push({ name, attributes });
    if (!token.endsWith("/")) stack.push(name);
  }
  if (stack.length || roots !== 1 || clean.slice(cursor).trim()) fail("Incomplete XML");
  if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(clean)) fail("Invalid XML entity");
  return tags;
}
const resources = {
  "excel/src/register.js": "src/register.ts",
  "excel/src/functions.html": "src/functions.html",
  "excel/generated/functions.json": "generated/functions.json",
};
function checkManifest() {
  const xml = read("manifest.xml"),
    tags = xmlTags(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("Manifest Id must be a GUID");
  const version = JSON.parse(read("package.json")).version + ".0";
  if (!xml.includes(`<Version>${version}</Version>`)) fail(`Manifest Version must be ${version}`);
  const namespaces = tags.filter((t) => t.name === "Namespace");
  if (namespaces.length !== 1 || !namespaces[0].attributes.resid) fail("Missing namespace");
  const strings = tags.filter((t) => t.name === "bt:String");
  const ns = namespaces[0].attributes.resid;
  if (!strings.some((t) => t.attributes.id === ns && t.attributes.DefaultValue === "SPECIAL"))
    fail("Namespace must be SPECIAL");
  const urls = tags.flatMap((t) =>
    Object.entries(t.attributes)
      .filter(([key, value]) => !key.startsWith("xmlns") && /^https?:/.test(value))
      .map(([, value]) => value),
  );
  for (const url of urls) {
    const parsed = new URL(url),
      path = parsed.pathname.slice(1);
    if (
      parsed.origin !== "https://localhost:3000" ||
      parsed.search ||
      parsed.hash ||
      !resources[path] ||
      !fs.existsSync(resolve(excel, resources[path]))
    )
      fail(`Missing manifest resource: ${url}`);
  }
  if (!urls.length) fail("Missing manifest resources");
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const destination = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(excel, "tsconfig.json"), "--rootDir", repo, "--outDir", destination],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("TypeScript build failed");
  const copy = (source, target) => {
    const path = resolve(destination, target);
    fs.mkdirSync(dirname(path), { recursive: true });
    fs.copyFileSync(source, path);
  };
  copy(resolve(repo, "wasm/js/special.js"), "wasm/js/special.js");
  for (const file of ["src/functions.html", "generated/functions.json"])
    copy(resolve(excel, file), `excel/${file}`);
  copy(resolve(excel, "manifest.xml"), "manifest.xml");
  const module = resolve(repo, "target/wasm/ricemath_special_wasm.wasm");
  if (fs.existsSync(module)) copy(module, "excel/src/ricemath_special_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built; build the wasm target before sideloading");
  for (const path of Object.keys(resources))
    if (!fs.existsSync(resolve(destination, path))) fail(`Missing built resource: ${path}`);
}
try {
  const [command, argument, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Too many arguments");
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build" && argument) build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
