import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as worksheet from "../src/functions.ts";

// The reference files of tests/ are read in place, with the bounds of the Rust tests.
const wasm = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(wasm, "RICEMATH_SPECIAL_WASM must name the built module");
setEngine(await load(readFileSync(wasm)));
const functions = worksheet as unknown as Record<string, (x: number) => number | number[][]>;
const rows = (file: string): string[][] =>
  readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), "utf8")
    .split("\n")
    .filter((line): boolean => line !== "" && !line.startsWith("#") && !line.startsWith("function"))
    .map((line): string[] => line.split("\t"));
const pairs = (value: number | number[][] | undefined): number[] => {
  assert.ok(Array.isArray(value) && value.length === 1, "a pair is one row");
  return value[0] ?? [];
};

await test("Given the Fresnel and trig reference rows, when each is replayed as a cell, then the bound of the Rust test holds", (): void => {
  let count = 0;
  for (const [name = "", xs = "", value = "", zero = ""] of rows("fresnel_trig/fresnel_trig.tsv")) {
    const slack = zero === "z" ? 2e-16 : 0;
    const run = functions[name];
    assert.ok(run, `No function ${name}`);
    const got = value.includes(",") ? pairs(run(Number(xs))) : [run(Number(xs)) as number];
    value.split(",").forEach((text, i): void => {
      const want = Number(text);
      const floor = Math.abs(want) < 2.2250738585072014e-308 ? 1e-300 : 0;
      const bound = 1e-15 * Math.abs(want) + slack + floor;
      assert.ok(Math.abs((got[i] ?? Number.NaN) - want) <= bound, `${name} ${xs}`);
    });
    count += 1;
  }
  assert.ok(count >= 400, `${String(count)} rows`);
});

await test("Given the Ei reference rows, when each is replayed as a cell, then the bound of the row holds", (): void => {
  let count = 0;
  for (const [name = "", xs = "", error = "", o = "", , scale = "", k = ""] of rows("ei/ei.tsv")) {
    const run = functions[name];
    assert.ok(run, `No function ${name}`);
    const x = Number(xs);
    if (error === "-") {
      const got = run(x) as number;
      assert.ok(Math.abs(got - Number(o)) / Number(scale) <= Number(k) * 2 ** -52, `${name} ${xs}`);
      count += 1;
    } else if (error === "-inf") {
      assert.equal(run(x), -Infinity, `${name} ${xs}`);
    } else {
      assert.throws((): unknown => run(x), { name: "#NUM!" }, `${name} ${xs}`);
    }
  }
  assert.ok(count >= 300, `${String(count)} rows`);
});

await test("Given an invalid input, when a function is called, then the cell shows #NUM!", (): void => {
  for (const [name, x] of [
    ["fresnel_c", Number.NaN],
    ["fresnel", Number.POSITIVE_INFINITY],
    ["cos_integral", -1],
    ["sin_cos_integral", 0],
    ["fresnel_f", -1],
    ["sinh_integral", 800],
    ["log_integral_offset", 1],
  ] as const) {
    const run = functions[name];
    assert.ok(run, name);
    assert.throws((): unknown => run(x), { name: "#NUM!" }, `${name}(${String(x)})`);
  }
});

await test("Given the two pair examples of the page, when replayed, then each cell matches", (): void => {
  const document = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
  const pattern =
    /<!-- pair example -->\n```text\n=SPECIAL\.(\w+)\(([^)]*)\) \| (\S+) \| (\S+)\n```/gu;
  let count = 0;
  for (const match of document.matchAll(pattern)) {
    const [, name = "", x = "", first = "", second = ""] = match;
    const run = functions[name.toLowerCase()];
    assert.ok(run, `No function ${name}`);
    const cells = pairs(run(Number(x))).map((v): string =>
      v.toPrecision(12).replace(/\.?0+$/u, ""),
    );
    assert.deepEqual(cells, [first, second], name);
    count += 1;
  }
  assert.equal(count, 2);
});
