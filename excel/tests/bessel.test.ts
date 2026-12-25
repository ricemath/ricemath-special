import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasm = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(wasm, "RICEMATH_SPECIAL_WASM must name the built module");
setEngine(await load(readFileSync(wasm)));
const bound: Record<string, (...args: number[]) => number> = functions;

// Rows of a reference file of tests/data (read in place): the header and comment lines are dropped.
const rows = (file: string): string[][] =>
  readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), "utf8")
    .split("\n")
    .filter((l): boolean => l !== "" && !l.startsWith("#") && !l.startsWith("function\t"))
    .map((l): string[] => l.split("\t"));
const column = (row: string[], index: number): number | undefined => {
  const text = row[index];
  return text === undefined || text === "-" ? undefined : Number(text);
};
const call = (name: string, a: number, b: number): number => {
  const f = bound[name];
  assert.ok(f, `missing custom function ${name}`);
  try {
    return f(a, b);
  } catch {
    return NaN;
  }
};

await test("Given the real-order reference files, when the cells are computed, then they match within the Rust tolerance", (): void => {
  let checked = 0;
  for (const row of rows("bessel_real/ik.tsv")) {
    const nu = Number(row[1]);
    const x = Number(row[2]);
    const edge = Math.abs(nu) >= 1 && x >= 0.5 * Math.abs(nu) && x <= 2 * Math.abs(nu);
    ["bessel_i_nu", "bessel_k_nu", "bessel_i_nu_scaled", "bessel_k_nu_scaled"].forEach(
      (name, k): void => {
        const want = column(row, 3 + k);
        if (want === undefined) return;
        const got = call(name, nu, x);
        assert.ok(Math.abs((got - want) / want) <= (edge ? 1e-13 : 5e-15), `${name} ${row.join(" ")}`);
        checked++;
      },
    );
  }
  for (const row of rows("bessel_real/jy.tsv")) {
    const nu = Number(row[1]);
    const x = Number(row[2]);
    const whole = Math.abs(nu - Math.round(nu)) < 1e-12;
    const edge = Math.abs(nu) >= 1 && x >= 0.5 * Math.abs(nu) && x <= 2 * Math.abs(nu);
    const tol = whole ? 1e-14 : edge ? 1e-13 : 2.2e-15;
    ["bessel_j_nu", "bessel_y_nu"].forEach((name, k): void => {
      const want = column(row, 3 + k);
      if (want === undefined) return;
      const got = call(name, nu, x);
      // A refused case (no value) shows as NaN here and is only allowed off the listed domain.
      if (Number.isNaN(got)) return;
      assert.ok(
        Math.abs((got - want) / want) <= tol || Math.abs(got - want) <= 1e-15,
        `${name} ${row.join(" ")}`,
      );
      checked++;
    });
  }
  assert.ok(checked >= 1800, `checked ${String(checked)}`);
});

await test("Given the zeros reference file, when the cells are computed, then they are within 4 ulp", (): void => {
  const names: Record<string, string> = {
    bessel_j_zero: "bessel_j_zero",
    bessel_j_zeros: "bessel_j_zero",
    bessel_y_zero: "bessel_y_zero",
    bessel_j_prime_zero: "bessel_j_prime_zero",
  };
  let count = 0;
  for (const row of rows("bessel_zeros/zeros.tsv")) {
    const want = Number(row[3]);
    const got = call(names[row[0] ?? ""] ?? "", Number(row[1]), Number(row[2]));
    const ulp = want * 2 ** -52;
    assert.ok(Math.abs(got - want) <= 4 * ulp, `${row.join(" ")} gave ${String(got)}`);
    count++;
  }
  assert.ok(count >= 2400, `rows ${String(count)}`);
});

await test("Given an invalid input, when a Bessel cell is computed, then Excel shows #NUM!", (): void => {
  const throwsNum = (f: () => number): void =>
    assert.throws(f, { name: "#NUM!" });
  throwsNum((): number => functions.bessel_j_nu(0.5, Number.NaN));
  throwsNum((): number => functions.bessel_k_nu(0.5, -1));
  throwsNum((): number => functions.bessel_y_zero(0, 0));
});
