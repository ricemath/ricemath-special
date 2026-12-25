import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as airyBessel from "../src/airy_bessel.ts";

const wasm = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(wasm, "RICEMATH_SPECIAL_WASM must name the built module");
setEngine(await load(readFileSync(wasm)));

type Excel = Record<string, (...args: number[]) => unknown>;
const root = new URL("../../", import.meta.url);
const withOrder = /^(spherical_bessel_[jy]|bessel_(jn|yn|in|ine|kn|kne))$/;
// Names of the C header that the folder does not offer. Each exception needs a reason; there is none.
const exceptions = new Set<string>();

/** The function names of the airy and Bessel families in the C header, without the f32 forms. */
export function headerNames(header: string): string[] {
  const names = [...header.matchAll(/^\s*int32_t rm_special_(\w+)\(/gm)].map((m) => m[1] ?? "");
  return [
    ...new Set(names.filter((n) => /^(airy|bessel|spherical_bessel)/.test(n) && !n.endsWith("_f32"))),
  ];
}

/** Header names with no function in the folder. */
export function missingNames(header: string, offered: Excel): string[] {
  return headerNames(header).filter(
    (n): boolean => !exceptions.has(n) && typeof offered[n] !== "function",
  );
}

/** Call one reference row; `n` is the order, or the last index of a filled list. */
function evaluate(f: Excel, name: string, n: number, x: number): number {
  const fn = f[name];
  assert.ok(fn, `missing custom function for ${name}`);
  if (name.endsWith("_zeros")) return (fn(x) as number[][])[0]?.[x - 1] ?? NaN;
  if (name.endsWith("_fill")) return (fn(x, n + 1) as number[][])[0]?.[n] ?? NaN;
  if (name === "airy" || name === "airy_scaled") return (fn(x) as number[][])[0]?.[0] ?? NaN;
  if (withOrder.test(name)) return fn(n, x) as number;
  return fn(x) as number;
}

function replay(file: string, offered: Excel): Set<string> {
  const eps = 2 ** -52;
  const lines = readFileSync(new URL(file, root), "utf8")
    .split("\n")
    .filter((l) => l && !l.startsWith("#"))
    .slice(1);
  const names = new Set<string>();
  const bad: string[] = [];
  let checked = 0;
  let errors = 0;
  for (const line of lines) {
    const c = line.split("\t");
    const hasN = c.length === 8;
    const name = c[0] ?? "";
    const error = c[hasN ? 3 : 2];
    const n = hasN ? Number(c[1]) : 0;
    const x = Number(c[hasN ? 2 : 1]);
    const [o = NaN, peer = NaN, scale = NaN, k = NaN] = c.slice(hasN ? 4 : 3).map(Number);
    names.add(name);
    if (error !== "-") {
      const kind = error?.startsWith("InvalidInput") ? "#NUM!" : "#VALUE!";
      try {
        evaluate(offered, name, n, x);
        bad.push(`${line}: no error`);
      } catch (e) {
        if ((e as Error).name !== kind && kind === "#NUM!") bad.push(`${line}: ${(e as Error).name}`);
      }
      errors++;
      continue;
    }
    const y = evaluate(offered, name, n, x);
    const bound = k * eps * scale;
    const okO = Math.abs(y - o) <= bound;
    const okX = Number.isNaN(peer) || Math.abs(y - peer) <= Math.max(bound, 1e-8 * scale);
    if (!(okO && okX)) bad.push(`${line} -> ${String(y)} (bound ${String(bound)})`);
    checked++;
  }
  assert.deepEqual(bad.slice(0, 10), [], `${file}: ${String(bad.length)} bad rows`);
  assert.ok(checked > 150, `${file}: ${String(checked)} rows`);
  assert.ok(errors > 0, "invalid rows present");
  return names;
}

const offered = airyBessel as unknown as Excel;

await test("Given the reference data, when the custom functions replay, then each header name has rows within bound", (): void => {
  const seen = new Set<string>();
  for (const file of ["tests/data/airy/airy.tsv", "tests/data/bessel/bessel.tsv"])
    for (const name of replay(file, offered)) seen.add(name);
  const header = readFileSync(new URL("capi/include/ricemath_special.h", root), "utf8");
  const wanted = headerNames(header);
  assert.ok(wanted.length >= 40, "header names read");
  assert.deepEqual(
    wanted.filter((n): boolean => !seen.has(n)),
    [],
    "every name has replayed rows",
  );
  assert.deepEqual(missingNames(header, offered), [], "coverage");
});

await test("Given a copy of the folder without one function, when coverage runs, then it names the function", (): void => {
  const header = readFileSync(new URL("capi/include/ricemath_special.h", root), "utf8");
  for (const name of headerNames(header)) {
    const incomplete = Object.fromEntries(Object.entries(offered).filter(([n]) => n !== name));
    assert.deepEqual(missingNames(header, incomplete), [name]);
  }
});

await test("Given an invalid input, when a new function is called, then the cell shows #NUM!", (): void => {
  for (const [name, args] of [
    ["airy_ai", [NaN]],
    ["bessel_k0", [NaN]],
    ["spherical_bessel_j", [1.5, 1]],
    ["bessel_j_fill", [1, -1]],
    ["bessel_jn", [0.5, 1]],
    ["airy_ai_zeros", [1.5]],
  ] as const) {
    assert.throws(() => offered[name]?.(...args), { name: "#NUM!" }, name);
  }
});
