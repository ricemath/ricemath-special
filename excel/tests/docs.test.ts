import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as airyBessel from "../src/airy_bessel.ts";
import * as worksheet from "../src/functions.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.ok(start >= 0, `Missing marker: ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```", "u").exec(
    document.slice(start + after.length),
  );
  assert.ok(match, `Missing ${language} block`);
  assert.ok(match[1]);
  return match[1];
}

function equalLines(actual: string, expected: string): void {
  const lines = actual.split("\n");
  const wanted = expected.split("\n");
  for (let index = 0; index < Math.max(lines.length, wanted.length); index++) {
    assert.equal(lines[index], wanted[index], `Example output line ${String(index + 1)}`);
  }
}

await test("Given the Excel document, when the example runs, then every output line matches", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const path = process.env.RICEMATH_SPECIAL_WASM;
  assert.ok(path, "RICEMATH_SPECIAL_WASM must name the built module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      path,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  equalLines(result.stdout, block(document, "text", marker));
});

await test("Given a changed output line, when compared, then the failure names that line", (): void => {
  const expected = block(readFileSync(documentUrl, "utf8"), "text", marker);
  const lines = expected.split("\n");
  lines[2] = "changed result";
  assert.throws((): void => {
    equalLines(lines.join("\n"), expected);
  }, /Example output line 3/u);
  assert.throws((): void => {
    equalLines(expected + "extra\n", expected);
  }, /Example output line/u);
});

await test("Given the example source, when documented, then the TypeScript block is identical", (): void => {
  assert.equal(
    block(readFileSync(documentUrl, "utf8"), "ts", marker),
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
});

await test("Given function metadata, when documented, then every Excel name has a table row", (): void => {
  const document =
    readFileSync(documentUrl, "utf8") +
    readFileSync(new URL("../README.md", import.meta.url), "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; name: string }[] };
  const documented = new Set(
    [...document.matchAll(/^\|\s*`SPECIAL\.([^`]+)`\s*\|/gm)].map(
      (match): string => match[1] ?? "",
    ),
  );
  for (const { id, name } of metadata.functions) {
    assert.ok(documented.has(name), `Missing function ${id}`);
  }
});

await test("Given the user document, when read, then required sections are present", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  for (const heading of [
    "In plain words",
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(document.includes(`## ${heading}\n`), `Missing section: ${heading}`);
  for (const heading of ["Build and sideload", "How it works", "Lint and tests"])
    assert.ok(document.includes(`### ${heading}\n`), `Missing section: ${heading}`);
  assert.doesNotMatch(document, /owner step|not run by the gate/iu);
  assert.doesNotMatch(document, /TODO/u);
});

await test("Given each function example on the page, when replayed through the add-in code, then the cell value matches", async (): Promise<void> => {
  const document = readFileSync(documentUrl, "utf8");
  const path = process.env.RICEMATH_SPECIAL_WASM;
  assert.ok(path, "RICEMATH_SPECIAL_WASM must name the built module");
  setEngine(await load(readFileSync(path)));
  const functions = { ...worksheet, ...airyBessel } as unknown as Record<
    string,
    (...values: number[]) => number | number[][]
  >;
  const shape = (value: number): string => value.toPrecision(12).replace(/\.?0+$/u, "");
  const pattern = /<!-- function example -->\n```text\n=SPECIAL\.(\w+)\(([^)]*)\) \| (.+)\n```/gu;
  let count = 0;
  for (const match of document.matchAll(pattern)) {
    const [, name = "", values = "", shown = ""] = match;
    const run = functions[name.toLowerCase()];
    assert.ok(run, `No function ${name}`);
    const result = run(...values.split(",").map(Number));
    const text =
      typeof result === "number" ? shape(result) : (result[0] ?? []).map(shape).join(" | ");
    assert.equal(text, shown, `Example of ${name}`);
    count += 1;
  }
  assert.equal(count, 152);
});
