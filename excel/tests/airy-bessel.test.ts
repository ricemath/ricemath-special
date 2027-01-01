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
    ...new Set(
      names.filter(
        (n) => /^(airy|bessel|spherical_bessel)/.test(n) && !/_(f32|ratio|i64)$/.test(n),
      ),
    ),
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
      const kind = error?.startsWith("NoConvergence") ? "#VALUE!" : "#NUM!";
      try {
        evaluate(offered, name, n, x);
        bad.push(`${line}: no error`);
      } catch (e) {
        if ((e as Error).name !== kind) bad.push(`${line}: ${(e as Error).name}`);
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

/**
 * Replay of the real-order and zero data. The columns after the arguments are the references of the
 * outputs; "-" is outside the f64 range and is not checked. A refused call (#NUM!) is counted.
 */
function replayReal(
  file: string,
  offered: Excel,
  outputs: (name: string) => number[],
): Set<string> {
  const lines = readFileSync(new URL(file, root), "utf8")
    .split("\n")
    .filter((l) => l && !l.startsWith("#"))
    .slice(1);
  const names = new Set<string>();
  const bad: string[] = [];
  let checked = 0;
  let refused = 0;
  for (const line of lines) {
    const c = line.split("\t");
    const name = c[0] ?? "";
    const args = [Number(c[1]), Number(c[2])];
    const want = c.slice(3).map(Number);
    names.add(name);
    if (want.every(Number.isNaN)) continue;
    let row: number[] | undefined;
    try {
      const value = offered[name]?.(...args);
      row = typeof value === "number" ? [value] : (value as number[][])[0];
    } catch (e) {
      assert.equal((e as Error).name, "#NUM!", line);
      refused += 1;
      continue;
    }
    const got = name.endsWith("_zeros") ? [row?.[(args[1] ?? 1) - 1]] : (row ?? []);
    const nu = args[0] ?? NaN;
    const x = args[1] ?? NaN;
    const jy = file.includes("/jy.tsv");
    const whole = Math.abs(nu - Math.round(nu)) < 1e-12;
    const transition = Math.abs(nu) >= 1 && x >= 0.5 * Math.abs(nu) && x <= 2 * Math.abs(nu);
    const relative = jy && whole ? 1e-14 : transition ? 1e-13 : jy ? 2.2e-15 : 5e-15;
    outputs(name).forEach((at, i): void => {
      const w = want[at] ?? NaN;
      const g = got[i] ?? NaN;
      if (
        !Number.isNaN(w) &&
        !(
          Math.abs(g - w) <=
          (file.includes("/zeros.tsv")
            ? 4 * Number.EPSILON * 2 ** Math.floor(Math.log2(w))
            : relative * Math.abs(w)) +
            (jy ? 1e-15 : 0)
        )
      )
        bad.push(`${line} -> ${String(g)}`);
    });
    checked += 1;
  }
  assert.deepEqual(bad.slice(0, 10), [], `${file}: ${String(bad.length)} bad rows`);
  assert.ok(checked > 100, `${file}: ${String(checked)} rows`);
  assert.ok(checked > refused / 4, `${file}: ${String(refused)} refused of ${String(checked)}`);
  return names;
}

const offered = airyBessel as unknown as Excel;

await test("Given the reference data, when the custom functions replay, then each header name has rows within bound", (): void => {
  const seen = new Set<string>();
  for (const file of ["tests/data/airy/airy.tsv", "tests/data/bessel/bessel.tsv"])
    for (const name of replay(file, offered)) seen.add(name);
  const jy = (n: string): number[] =>
    n === "bessel_jy_nu" ? [0, 1] : n === "bessel_j_nu" ? [0] : [1];
  const ik = (n: string): number[] =>
    ({ bessel_i_nu: [0], bessel_k_nu: [1], bessel_i_nu_scaled: [2], bessel_k_nu_scaled: [3] })[
      n
    ] ?? [0, 1];
  for (const name of replayReal("tests/data/bessel_real/jy.tsv", offered, jy)) seen.add(name);
  for (const name of replayReal("tests/data/bessel_real/ik.tsv", offered, ik)) seen.add(name);
  for (const name of replayReal("tests/data/bessel_zeros/zeros.tsv", offered, () => [0]))
    seen.add(name);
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
    ["bessel_j_nu", [201, 1]],
    ["bessel_i_nu", [0, -1]],
    ["bessel_j_zero", [0, 0]],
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
