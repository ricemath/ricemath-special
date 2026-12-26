import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtures, fromBits, results } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_SPECIAL_RESULTS;
assert.ok(path, "RICEMATH_SPECIAL_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(wasm, "RICEMATH_SPECIAL_WASM must name the built module");
const special = await load(readFileSync(wasm));
setEngine(special);
const customName = (member: string): string =>
  member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
const registrations = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
// The Excel add-in is a separate language folder with its own function list (48 cells). The Airy,
// Bessel and spherical Bessel members are wasm-only here: the list members (airy, fill, zeros)
// return a whole array that one Excel cell cannot hold, and the scalar ones have no registration
// in excel/src/functions.ts and no fixture rows in the Excel results file.
// The complex zeta, Hardy Z, zeta zero and Dirichlet members are wasm-only too: the complex ones
// return a pair and the character one returns properties, which one Excel cell cannot hold, and the
// real ones (Hardy Z, Gram point, zeta zero, Stieltjes constant) have no Excel fixture rows yet.
const wasmOnly =
  /^(airy|bessel|sphericalBessel|zetaComplex|hurwitzZetaComplex|riemannSiegelTheta|hardyZ|gramPoint|zetaZero|stieltjesGamma|dirichlet)/;
// The stable helpers replay tests/data/stable.dat in stable.test.ts, not the fixture plan.
const stableNames = new Set(
  "log1pexp log1mexp logaddexp logsubexp logsumexp logsumexp_weighted logit expit log_expit xlogy xlog1py entr rel_entr sinc sinc_pi cosm1 exprel powm1 sqrt1pm1 log1pmx hypot3".split(
    " ",
  ),
);
// The distribution functions replay tests/data/distributions/distributions.tsv in distributions.test.ts.
for (const name of "chi2_cdf chi2_sf chi_square_quantile chi_square_quantile_upper gamma_dist_cdf gamma_dist_sf gamma_dist_quantile poisson_cdf poisson_sf student_t_sf student_t_ppf student_t_two_sided_quantile f_quantile f_quantile_upper binomial_sf neg_binomial_cdf".split(
  " ",
)) {
  stableNames.add(name);
}
const wrapperMembers = (): string[] =>
  Object.keys(special.f64).filter(
    (name): boolean =>
      name !== "call" &&
      name !== "callArray" &&
      !wasmOnly.test(name) &&
      !stableNames.has(customName(name)),
  );
function coverage(bindings: typeof bound): void {
  for (const member of wrapperMembers()) {
    assert.ok(bindings[customName(member)], `missing custom function for ${member}`);
    const id = customName(member).toUpperCase();
    assert.equal(registrations.split(`@customfunction ${id}\n`).length, 2, member);
  }
}
const referenceReplayed = new Set([
  ...["fresnel_c", "fresnel_s", "fresnel_f", "fresnel_g", "sin_integral", "sin_integral_si"],
  ...["cos_integral", "cos_integral_cin", "sinh_integral", "cosh_integral", "trig_integral_f"],
  ...["trig_integral_g", "expint_ein", "expint_ei", "expint_ei_scaled", "log_integral"],
  ...["log_integral_offset", "fresnel", "sin_cos_integral"],
]);
const bound: Record<string, (...args: number[]) => number | number[][]> = Object.fromEntries(
  Object.entries(functions).filter(([name]): boolean => !stableNames.has(name)),
) as Record<string, (...args: number[]) => number | number[][]>;

await test("Given all fixtures, when bound functions replay, then bits and Excel errors match", (): void => {
  coverage(bound);
<<<<<<< HEAD
  assert.equal(Object.keys(bound).length, 57, "all wrapper functions have bindings");
=======
  assert.equal(Object.keys(bound).length, 67, "all wrapper functions have bindings");
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
  const native = results(readFileSync(path, "utf8"));
  const extra = results(
    execFileSync("target/debug/examples/fixture_results", ["--extra"], { encoding: "utf8" }),
  );
  const struve = results(
    execFileSync("target/debug/examples/fixture_results", ["--struve"], { encoding: "utf8" }),
  );
  let replayed = 0;
  const seen = new Map<string, number>();
  for (const row of [...native, ...extra, ...struve]) {
    if (row.precision !== "f64") continue;
    const fn = bound[row.name ?? ""];
    assert.ok(fn, `missing custom function for ${row.name ?? "unknown"}`);
    const args = row.args === "-" ? [] : (row.args ?? "").split(",").map(fromBits);
    if (row.status === "0") {
      assert.notEqual(row.value, "-", row.row);
      assert.ok(Object.is(fn(...args), fromBits(row.value ?? "")), row.row);
    } else {
      const kind = Number(row.status) & 255;
      assert.equal(row.value, "-", row.row);
      assert.throws(
        (): unknown => fn(...args),
        { name: kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!" },
        row.row,
      );
    }
    replayed++;
    seen.set(row.name ?? "", (seen.get(row.name ?? "") ?? 0) + 1);
  }
  const rows = fixtures().filter((row): boolean => row.precision === "f64");
<<<<<<< HEAD
  // The Bessel functions of real order and the Bessel zeros replay from tests/data (bessel.test.ts).
  for (const name of Object.keys(bound).filter((n): boolean => !n.startsWith("bessel_"))) {
    assert.equal(seen.get(name), rows.filter((row): boolean => row.function === name).length, name);
    assert.ok(seen.get(name), `${name} has fixture coverage`);
  }
  console.log(`Excel replay: ${String(replayed)} f64 R rows; all 57 wrapper members covered`);
=======
  // The Fresnel, trig and Ei functions are replayed in fresnel_trig.test.ts from their own reference files.
  for (const name of Object.keys(bound).filter((n): boolean => !referenceReplayed.has(n))) {
    assert.equal(seen.get(name), rows.filter((row): boolean => row.function === name).length, name);
    assert.ok(seen.get(name), `${name} has fixture coverage`);
  }
  console.log(`Excel replay: ${String(replayed)} f64 R rows; all 67 wrapper members covered`);
>>>>>>> e4e4222e2a760aca781ea189730469fc39e5d563
});

await test("Given absent result bits, when parsing an error, then dash stays absent", (): void => {
  assert.equal(results("R\tf64\tgamma\trow\t0000000000000000\t2\t-\t-\nEND 1")[0]?.value, "-");
  assert.ok(Object.is(fromBits("8000000000000000"), -0));
  assert.throws((): number => fromBits("-"));
});

await test("Given a missing binding, when coverage runs, then it names the wrapper member", (): void => {
  for (const member of wrapperMembers()) {
    const incomplete = Object.fromEntries(
      Object.entries(bound).filter(([name]): boolean => name !== customName(member)),
    );
    assert.throws(
      (): void => {
        coverage(incomplete);
      },
      {
        message: `missing custom function for ${member}`,
      },
    );
  }
});
