import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as extended from "../src/extended.ts";
import type { Cell } from "../src/measured.ts";

const path = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(path);
const special = await load(readFileSync(path));
setEngine(special);
const scalar = extended as unknown as Record<string, (...args: number[]) => number>;
const measured = extended as unknown as Record<
  string,
  (...args: (number | number[][])[]) => Cell[][]
>;
function lines(file: string): string[] {
  return readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), "utf8")
    .split("\n")
    .filter((line): boolean => Boolean(line) && !line.startsWith("#"));
}
function close(got: number, want: number, tol: number, label: string): void {
  assert.ok(Math.abs(got - want) <= tol * Math.max(Math.abs(want), Number.MIN_VALUE), label);
}

await test("Given generated Fermi and Bose data, when worksheet scalar forms replay, then reference values and error cells match", (): void => {
  const seen = new Set<string>();
  for (const line of lines("polylog/polylog.tsv").slice(1)) {
    const [name = "", s = "", x = "", error, expected = "", tolerance = ""] = line.split("\t");
    if (!name.startsWith("fermi_dirac") && name !== "bose_einstein") continue;
    const run = scalar[name];
    assert.ok(run, name);
    const args =
      name === "bose_einstein" || name === "fermi_dirac" ? [Number(s), Number(x)] : [Number(x)];
    if (error !== "-" && error !== "NS-OK") {
      assert.throws((): number => run(...args), { name: "#NUM!" }, line);
    } else {
      try {
        close(run(...args), Number(expected), Number(tolerance), line);
      } catch (e) {
        if (error !== "NS-OK") throw e;
        assert.match((e as Error).message, /not supported/u);
      }
    }
    seen.add(name);
  }
  assert.equal(seen.size, 5);
});

await test("Given generated Kummer points, when plain and regularized worksheet forms replay a bounded grid, then reference values agree", (): void => {
  for (const name of ["hyp1f1", "hyp1f1_regularized"]) {
    const run = scalar[name];
    assert.ok(run);
    let count = 0;
    for (const line of lines("hyp1f1/hyp1f1.tsv")) {
      const [kind, data = ""] = line.split("\t");
      if (kind !== name) continue;
      for (const point of data.split(";")) {
        const [a = 0, b = 0, x = 0, value = 0, nearZero = 0] = point.split(",").map(Number);
        if (Math.abs(a) > 5 || b <= 0 || b > 10 || Math.abs(x) > 10 || nearZero > 0.5) continue;
        close(run(a, b, x), value, 1e-13, point);
        count++;
      }
    }
    assert.ok(count >= 20, `${name}: ${String(count)} reference rows`);
  }
});

await test("Given newer uncertainty references, when _U and propagation forms replay, then value, deviation and derivative agree", (): void => {
  const seen = new Set<string>();
  for (const line of lines("uncertain_reference_newer.tsv")) {
    const [name = "", input = "", value = "", derivatives = ""] = line.split("\t");
    if (!/^(bose_einstein|fermi_dirac|hyp1f1)_(u|propagate)$/u.test(name)) continue;
    const values = input.split("|").map(Number);
    const deviations = values.map((_, i): number => (i === values.length - 1 ? 0.01 : 0));
    const run = measured[name];
    assert.ok(run);
    const args: (number | number[][])[] = [...values, ...deviations];
    if (name.endsWith("_propagate"))
      args.push([
        [1, 0],
        [0, 1],
      ]);
    const row = run(...args)[0];
    assert.ok(row);
    const derivative = Number(derivatives.split("|").at(-1));
    close(Number(row[0]), Number(value), 1e-12, line);
    close(Number(row[1]), Math.abs(derivative) * 0.01, 1e-12, line);
    if (name.endsWith("_propagate")) close(Number(row.at(-1)), derivative, 1e-12, line);
    seen.add(name);
  }
  assert.equal(seen.size, 5);
});

await test("Given C registry IDs and a batch range, when called, then native metadata round trips and good rows survive an error", (): void => {
  assert.equal(extended.function_count(), 47);
  for (let id = 0; id < extended.function_count(); id++) {
    const name = extended.function_name(id);
    assert.equal(extended.function_id(name), id);
    assert.ok(extended.function_arity(id) >= 1);
  }
  assert.deepEqual(extended.call_batch("gamma", [[1], [2]]), [
    [1, 0],
    [1, 0],
  ]);
  const bad = extended.call_batch("gamma", [[1], [0], [2]]);
  const badRow = bad[1];
  assert.ok(badRow);
  assert.equal(badRow[1], 2);
  assert.equal((badRow[0] as unknown as Error).name, "#NUM!");
  assert.equal(bad[2]?.[0], 1);
  for (const id of [-1, 0.5, NaN, Infinity, 4294967296]) {
    assert.throws((): string => extended.function_name(id), { name: "#NUM!" });
    assert.throws((): number => extended.function_arity(id), { name: "#NUM!" });
  }
  assert.throws((): number => extended.function_id("unknown"), { name: "#NUM!" });
  assert.throws((): number => extended.function_id("gamma\0junk"), { name: "#VALUE!" });
  assert.throws((): Cell[][] => extended.call_batch("gamma", [[1, 2]]), { name: "#VALUE!" });
  assert.throws((): Cell[][] => extended.fermi_dirac_u(1, 0, 0, -1), { name: "#NUM!" });
  assert.throws((): Cell[][] => extended.fermi_dirac_propagate(1, 0, 0, 1, [[1]]), {
    name: "#VALUE!",
  });
});

await test("Given generated Gauss points, when both worksheet forms replay, then their values match the reference", (): void => {
  const seen = new Set<string>();
  for (const line of lines("hyp2f1/hyp2f1_core.tsv").slice(1)) {
    const [name = "", ...fields] = line.split("\t");
    const run = scalar[name];
    assert.ok(run, name);
    const r = fields.slice(0, 5).map(Number);
    // Replay a bounded interior grid; the Rust tests cover the full numerical region.
    if (r.slice(0, 3).some((v): boolean => v <= 0 || v > 5) || Math.abs(r[3] ?? 0) > 0.5) continue;
    close(run(...r.slice(0, 4)), r[4] ?? 0, 1e-13, line);
    seen.add(name);
  }
  assert.equal(seen.size, 2);
});

await test("Given generated complex error points, when all four worksheet functions replay, then both components meet the fixture bound", (): void => {
  const table = extended as unknown as Record<string, (...args: number[]) => number[][]>;
  const seen = new Set<string>();
  for (const line of lines("faddeeva/faddeeva.tsv")) {
    const [name = "", ...fields] = line.split("\t");
    if (!["faddeeva_w", "erf_complex", "erfc_complex", "erfi_complex"].includes(name)) continue;
    const run = table[name];
    assert.ok(run);
    const args = fields.slice(0, 2).map(Number);
    if (fields[3] !== "-") {
      assert.throws((): number[][] => run(...args), { name: "#NUM!" }, line);
    } else {
      const row = run(...args)[0];
      assert.ok(row);
      assert.equal(row.length, 2);
      const bound = Number(fields[7]) * Number.EPSILON * Number(fields[6]);
      assert.ok(Math.abs((row[0] ?? 0) - Number(fields[4])) <= bound, line);
      assert.ok(Math.abs((row[1] ?? 0) - Number(fields[5])) <= bound, line);
    }
    seen.add(name);
  }
  assert.equal(seen.size, 4);
});

await test("Given a square invalid correlation matrix, when propagation runs, then Excel shows VALUE", (): void => {
  assert.throws(
    (): Cell[][] =>
      extended.fermi_dirac_propagate(1, 0, 0, 1, [
        [1, 2],
        [2, 1],
      ]),
    { name: "#VALUE!" },
  );
  const row = extended.fermi_dirac_propagate(1, 0, 0, 0.1, [
    [1, 0],
    [0, 1],
  ])[0];
  assert.ok(row);
  assert.equal((row[3] as unknown as Error).name, "#N/A");
});
