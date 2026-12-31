import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as worksheet from "../src/zeta_complex.ts";

const path = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(path, "RICEMATH_SPECIAL_WASM must name the built module");
const special = await load(readFileSync(path));
setEngine(special);

type Run = (...values: number[]) => number | number[][];
const functions = worksheet as unknown as Record<string, Run>;
const cases: [string, string, number][] = [
  ["hurwitz_zeta_complex", "hurwitzZetaComplex", 3],
  ["hardy_z", "hardyZ", 1],
  ["gram_point", "gramPoint", 1],
  ["dirichlet_l", "dirichletL", 4],
  ["dirichlet_value", "dirichletValue", 3],
  ["dirichlet_props", "dirichletCharacter", 2],
];

function result(name: string, args: number[]): number[] {
  const binding =
    name === "dirichlet_value"
      ? "dirichlet_character_value"
      : name === "dirichlet_props"
        ? "dirichlet_character_info"
        : name;
  const run = functions[binding];
  assert.ok(run, `No function ${binding}`);
  const value = run(...args);
  return typeof value === "number" ? [value] : (value[0] ?? []);
}

// The limits are the existing zeta replay bounds in wasm/tests/zeta_complex.mjs.
function reference(name: string, r: number[], got: number[], line: string): void {
  const re = r[4] ?? 0;
  const im = r[5] ?? 0;
  const error = Math.hypot((got[0] ?? 0) - re, got.length === 2 ? (got[1] ?? 0) - im : 0);
  const limit =
    name === "hardy_z"
      ? (r[0] ?? 0) < 1e4
        ? 1e-9
        : 5e-8
      : name === "gram_point"
        ? 1e-8
        : (name === "hurwitz_zeta_complex" ? 1e-10 : name === "dirichlet_value" ? 1e-14 : 1e-9) *
          Math.max(1, Math.hypot(re, im));
  assert.ok(error <= limit, line);
}

await test("Given generated zeta and character data, when the six Excel bindings replay it, then values and spill shapes match", (): void => {
  const seen = new Set<string>();
  const wrapper = special.f64 as unknown as Record<string, Run>;
  for (const file of ["zeta_complex.tsv", "dirichlet_characters.tsv"]) {
    const text = readFileSync(
      new URL(`../../tests/data/zeta_complex/${file}`, import.meta.url),
      "utf8",
    );
    for (const line of text.split("\n")) {
      const [name = "", ...fields] = line.split("\t");
      const entry = cases.find(([candidate]): boolean => candidate === name);
      if (!entry) continue;
      const [, member, arity] = entry;
      const r = fields.map(Number);
      const args =
        name === "dirichlet_l" ? [r[2] ?? 0, r[3] ?? 0, r[0] ?? 0, r[1] ?? 0] : r.slice(0, arity);
      const got = result(name, args);
      if (name === "dirichlet_props") {
        assert.deepEqual(got, [r[2], r[3], r[4], r[5]], line);
      } else {
        const fn = wrapper[member];
        assert.ok(fn, member);
        const expected = fn(...args);
        assert.deepEqual(
          got,
          typeof expected === "number" ? [expected] : Array.from(expected as unknown as number[]),
          line,
        );
        reference(name, r, got, line);
      }
      seen.add(name);
    }
  }
  assert.deepEqual([...seen].sort(), cases.map(([name]): string => name).sort());
});

await test("Given invalid domains or integer labels, when Excel bindings run, then NUM errors preserve the failure", (): void => {
  for (const [name, args] of [
    ["hurwitz_zeta_complex", [2, 0, 0]],
    ["hardy_z", [Infinity]],
    ["gram_point", [-2]],
    ["gram_point", [0.5]],
    ["dirichlet_value", [8, 2, 1]],
    ["dirichlet_value", [5, 1.5, 1]],
    ["dirichlet_props", [5, NaN]],
    ["dirichlet_l", [-1, 0, 5, 2]],
    ["dirichlet_l", [1, 0, 5, 1]],
  ] as [string, number[]][]) {
    assert.throws((): number[] => result(name, args), { name: "#NUM!" }, name);
  }
});

await test("Given the assigned C functions, when coverage is checked, then each has a replayed binding or an exact wasm boundary reason and no Excel gap", (): void => {
  const assigned = `bose_einstein bose_einstein_propagate bose_einstein_u bulk_stats_merge
    call_batch call_batch_stats dirichlet_character_info dirichlet_character_value dirichlet_l
    erf_complex erfc_complex erfi_complex faddeeva_w fermi_dirac fermi_dirac_propagate
    fermi_dirac_u fermi_dirac_half fermi_dirac_minus_half fermi_dirac_three_halves
    function_arity function_count function_id function_name gram_point hardy_z
    hurwitz_zeta_complex hyp1f1 hyp1f1_u hyp1f1_regularized hyp2f1 hyp2f1_regularized`.split(
    /\s+/u,
  );
  const document = readFileSync(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  const reasons = new Map(
    document
      .split("\n")
      .filter((line): boolean => line.startsWith("| excel |"))
      .map((line): [string, string] => {
        const fields = line.split("|");
        return [fields[2]?.trim() ?? "", fields[3]?.trim() ?? ""];
      }),
  );
  const gaps = new Set(
    readFileSync(new URL("../../tools/language_gaps/excel.txt", import.meta.url), "utf8")
      .split("\n")
      .filter((line): boolean => !line.startsWith("#"))
      .join(" ")
      .split(/\s+/u),
  );
  let excluded = 0;
  for (const name of assigned) {
    assert.ok(!gaps.has(name), `${name} is still a gap`);
    if (name in functions) {
      assert.ok(!reasons.has(name), `Unnecessary exception: ${name}`);
      continue;
    }
    assert.match(reasons.get(name) ?? "", /wasm|C addresses/u, name);
    assert.ok(!(`rm_special_${name}` in special.exports), `${name} has a native wasm export`);
    assert.throws((): Float64Array => special.f64.call(name, []), /unknown function name/u, name);
    excluded++;
  }
  assert.equal(assigned.length, 31);
  assert.equal(excluded, 25);
});
