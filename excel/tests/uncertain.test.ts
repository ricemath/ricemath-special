import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as measured from "../src/uncertain.ts";

const path = process.env.RICEMATH_SPECIAL_WASM ?? "target/wasm/ricemath_special_wasm.wasm";
setEngine(await load(await readFile(path)));

type Row = (number | string)[][];
const plainFns = plain as unknown as Record<string, (...a: number[]) => number>;
const uncertainFns = measured as unknown as Record<string, (...a: number[]) => Row>;
const reference = (
  await readFile(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")
)
  .split("\n")
  .filter((line): boolean => line !== "" && !line.startsWith("#"))
  .map((line): string[] => line.split("\t"))
  .filter((c): boolean => (c[0] ?? "").endsWith("_u"));
const bits = (x: number): bigint => new BigUint64Array(new Float64Array([x]).buffer)[0] ?? 0n;
const near = (a: number, b: number, tol: number): boolean =>
  Math.abs(a - b) <= tol * Math.abs(b) + 1e-300;

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let checked = 0;
  for (const [name = "", x = "", v = "", d = ""] of reference) {
    const fn = uncertainFns[name];
    assert.ok(fn, `${name} exists`);
    const inputs = x.split("|").map(Number);
    const slopes = d.split("|").map((s): number => (s === "-" ? 0 : Number(s)));
    const sd = 0.01;
    const deviations = d.split("|").map((s): number => (s === "-" ? 0 : sd));
    const row = fn(...inputs, ...deviations);
    assert.equal(row.length, 1);
    const [value, stdDev, note] = row[0] ?? [];
    // The value has the bits of the plain call.
    const base = plainFns[name.slice(0, -2)];
    assert.ok(base, `${name} has a plain function`);
    assert.equal(bits(value as number), bits(base(...inputs)), `${name}(${x}) value bits`);
    assert.ok(
      near(value as number, Number(v), 1e-9) || Math.abs(Number(v)) < 1e-300,
      `${name}(${x}) value`,
    );
    if (note === "") {
      const expected = Math.sqrt(slopes.reduce((sum, g): number => sum + (g * sd) ** 2, 0));
      assert.ok(
        near(stdDev as number, expected, 1e-8),
        `${name}(${String(x)}) std_dev ${String(stdDev)} vs ${expected.toString()}`,
      );
    } else {
      assert.match(String(note), /^near_limit: \w+$/u);
    }
    checked += 1;
  }
  assert.ok(checked >= 40, `${String(checked)} rows`);
});

await test("Given empty or zero deviations, when run, then the result is exact", (): void => {
  const fn = uncertainFns.erf_u as (...a: number[]) => Row;
  const empty = fn(0.5, undefined as unknown as number);
  assert.deepEqual(empty, [[plain.erf(0.5), 0, ""]]);
  assert.deepEqual(fn(0.5, 0), empty);
});

await test("Given a bad deviation or a bad value, when run, then the add-in error names the input", (): void => {
  const fn = uncertainFns.erf_u as (...a: number[]) => Row;
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): Row => fn(0.5, bad), { name: "#NUM!", message: /std_dev/u });
  }
  assert.throws((): Row => fn(NaN, 0.1), { name: "#NUM!", message: /x/u });
});

await test("Given a value near its limit, when run, then the note names the input", (): void => {
  const fn = uncertainFns.erf_inv_u as (...a: number[]) => Row;
  const [value, stdDev, note] = fn(0.99, 0.01)[0] ?? [];
  assert.equal(note, "near_limit: p");
  assert.ok(typeof value === "number" && typeof stdDev === "number" && stdDev > 0);
});

await test("Given the plain call, when run beside _U, then the plain call is unchanged", (): void => {
  assert.equal(plain.erf(0.5), 0.5204998778130465);
  assert.equal(typeof plain.gamma(4.5), "number");
});
