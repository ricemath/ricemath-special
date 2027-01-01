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
    .filter(
      (line): boolean => Boolean(line) && !line.startsWith("#") && !line.startsWith("function\t"),
    );
}
function close(got: number, want: number, bound: number, label: string): void {
  assert.ok(
    Number.isFinite(got) && Math.abs(got - want) <= bound,
    `${label}: ${String(got)} versus ${String(want)}`,
  );
}

await test("Given generated Lambert and omega rows, when all ten plain forms replay, then values and errors match", (): void => {
  const seen = new Set<string>();
  for (const line of lines("lambert_w/lambert_w.tsv")) {
    const [name = "", x = "", error, expected = "", , scale = "", k = ""] = line.split("\t");
    if (name.endsWith("_u")) continue;
    const run = scalar[name];
    assert.ok(run, name);
    if (error !== "-") assert.throws((): number => run(Number(x)), { name: "#NUM!" }, line);
    else close(run(Number(x)), Number(expected), Number(k) * Number.EPSILON * Number(scale), line);
    seen.add(name);
  }
  assert.equal(seen.size, 10);
});

await test("Given generated polylogarithm rows, when the worksheet replays them, then values and domain errors match", (): void => {
  let count = 0;
  for (const line of lines("polylog/polylog.tsv")) {
    const [name, s = "", x = "", error, expected = "", tolerance = ""] = line.split("\t");
    if (name !== "polylog") continue;
    const run = (): number => extended.polylog(Number(s), Number(x));
    if (error !== "-" && error !== "NS-OK") assert.throws(run, { name: "#NUM!" }, line);
    else {
      try {
        close(
          run(),
          Number(expected),
          Number(tolerance) * Math.max(Math.abs(Number(expected)), Number.MIN_VALUE),
          line,
        );
      } catch (e) {
        if (error !== "NS-OK") throw e;
        assert.match((e as Error).message, /not supported/u);
      }
    }
    count++;
  }
  assert.ok(count > 20);
});

await test("Given generated Kummer forms, when logarithmic M replays an interior grid, then references agree", (): void => {
  let logarithms = 0;
  for (const line of lines("hyp1f1/hyp1f1.tsv")) {
    const [name, data = ""] = line.split("\t");
    if (name !== "ln_hyp1f1") continue;
    for (const point of data.split(";")) {
      const [a = 0, b = 0, x = 0, value = 0, sign = 0] = point.split(",").map(Number);
      if (Math.abs(a) > 5 || b <= 0 || b > 10 || Math.abs(x) > 10) continue;
      const result = extended.ln_hyp1f1(a, b, x);
      assert.equal(result.length, 1);
      assert.equal(result[0]?.length, 2);
      close(result[0][0] ?? NaN, value, 1e-12 * Math.max(1, Math.abs(value)), point);
      assert.equal(result[0][1], sign, point);
      logarithms++;
    }
  }
  assert.ok(logarithms >= 5);
});

await test("Given generated Tricomi points, when U replays, then supported values and unsupported errors agree", (): void => {
  let tricomi = 0;
  for (const line of lines("hyp1f1/forms.tsv")) {
    const [name, data = ""] = line.split("\t");
    if (name !== "hyperu_u") continue;
    for (const point of data.split(";")) {
      const [a = 0, b = 0, x = 0, , value = 0] = point.split(",").map(Number);
      let result: number;
      try {
        result = extended.hyperu(a, b, x);
      } catch (e) {
        assert.match((e as Error).message, /not supported/u);
        continue;
      }
      close(result, value, 1e-12 * Math.max(1, Math.abs(value)), point);
      tricomi++;
    }
  }
  assert.ok(tricomi >= 20, `${String(tricomi)} supported points`);
});

await test("Given generated Voigt rows, when the profile and its three derivatives replay, then all bounds and error cells match", (): void => {
  const seen = new Set<string>();
  for (const line of lines("faddeeva/faddeeva.tsv")) {
    const [name = "", ...fields] = line.split("\t");
    if (!name.startsWith("voigt_profile") || name.endsWith("_u")) continue;
    const run = scalar[name];
    assert.ok(run);
    const args = fields.slice(0, 3).map(Number);
    if (fields[3] !== "-") assert.throws((): number => run(...args), { name: "#NUM!" }, line);
    else
      close(
        run(...args),
        Number(fields[4]),
        Number(fields[7]) * Number.EPSILON * Number(fields[6]),
        line,
      );
    seen.add(name);
  }
  assert.equal(seen.size, 4);
});

await test("Given generated zeta data, when complex zeta, theta, zeros and Stieltjes calls replay, then references and spill shape match", (): void => {
  const seen = new Set<string>();
  for (const line of lines("zeta_complex/zeta_complex.tsv")) {
    const [name = "", ...fields] = line.split("\t");
    if (!["zeta_complex", "riemann_siegel_theta", "zeta_zero", "stieltjes_gamma"].includes(name))
      continue;
    const r = fields.map(Number);
    const want = r[4] ?? 0;
    if (name === "zeta_complex") {
      const result = extended.zeta_complex(r[0] ?? 0, r[1] ?? 0);
      assert.equal(result.length, 1);
      assert.equal(result[0]?.length, 2);
      const im = r[5] ?? 0;
      assert.ok(
        Math.hypot((result[0][0] ?? NaN) - want, (result[0][1] ?? NaN) - im) <=
          1e-9 * Math.max(1, Math.hypot(want, im)),
        line,
      );
      assert.deepEqual(result[0], special.f64.zetaComplex(r[0] ?? 0, r[1] ?? 0));
    } else {
      const run = scalar[name];
      assert.ok(run);
      const tolerance =
        name === "zeta_zero"
          ? 1e-7
          : (name === "stieltjes_gamma" ? 1e-15 : 1e-10) * Math.max(1, Math.abs(want));
      close(run(r[0] ?? 0), want, tolerance, line);
    }
    seen.add(name);
  }
  assert.equal(seen.size, 4);
});

await test("Given newer uncertainty references, when all six measured forms and polylog propagation replay, then values, deviations and derivatives agree", (): void => {
  const seen = new Set<string>();
  for (const line of lines("uncertain_reference_newer.tsv")) {
    const [name = "", input = "", value = "", derivatives = ""] = line.split("\t");
    if (
      !/^(hyperu_u|lambert_w0_u|lambert_wm1_u|wright_omega_u|voigt_profile_u|polylog_u|polylog_propagate)$/u.test(
        name,
      )
    )
      continue;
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
    assert.equal(row.length, name.endsWith("_propagate") ? 5 : 3);
    const derivative = Number(derivatives.split("|").at(-1));
    close(Number(row[0]), Number(value), 1e-12, line);
    close(Number(row[1]), Math.abs(derivative) * 0.01, 1e-12, line);
    if (name.endsWith("_propagate")) {
      close(Number(row[4]), derivative, 1e-12, line);
      assert.equal((row[3] as unknown as Error).name, "#N/A");
    }
    if (!name.endsWith("_propagate")) {
      const exact = run(...values, ...values.map((): number => 0))[0];
      assert.ok(exact);
      assert.equal(exact[1], 0);
    }
    seen.add(name);
  }
  assert.equal(seen.size, 7);
});

await test("Given invalid integer, real, uncertainty and correlation inputs, when worksheet calls run, then errors survive the wasm boundary", (): void => {
  for (const x of [-1, 1.5, NaN, Infinity, 4294967296]) {
    assert.throws((): number => extended.stieltjes_gamma(x), { name: "#NUM!" });
    assert.throws((): number => extended.zeta_zero(x), { name: "#NUM!" });
  }
  assert.throws((): number => extended.zeta_zero(0), { name: "#NUM!" });
  assert.throws((): number => extended.stieltjes_gamma(21), { name: "#NUM!" });
  assert.throws((): number[][] => extended.zeta_complex(1, 0), { name: "#NUM!" });
  assert.throws((): number => extended.hyperu(1, 2, -1), { name: "#NUM!" });
  assert.throws((): number[][] => extended.ln_hyp1f1(NaN, 2, 1), { name: "#NUM!" });
  assert.throws((): number => extended.voigt_profile(0, -1, 1), { name: "#NUM!" });
  assert.throws((): number => extended.riemann_siegel_theta(Infinity), { name: "#NUM!" });
  assert.throws((): Cell[][] => extended.hyperu_u(1, 2, 1, 0, 0, -1), { name: "#NUM!" });
  assert.throws((): Cell[][] => extended.polylog_propagate(2, 0.3, 0, 1, [[1]]), {
    name: "#VALUE!",
  });
  assert.throws(
    (): Cell[][] =>
      extended.polylog_propagate(2, 0.3, 0, 1, [
        [1, 2],
        [2, 1],
      ]),
    { name: "#VALUE!" },
  );
});

await test("Given the 31 assigned C names, when Excel coverage is checked, then 28 registered bindings and three technical exclusions leave no assigned gap", (): void => {
  const assigned =
    "hyperu hyperu_u lambert_w0 lambert_w0_u lambert_w0_branch lambert_w0_prime lambert_w0_prime_branch lambert_wm1 lambert_wm1_u lambert_wm1_branch lambert_wm1_prime lambert_wm1_prime_branch ln_hyp1f1 polylog polylog_propagate polylog_u riemann_siegel_theta stieltjes_gamma summary_init summary_merge summary_values_get voigt_profile voigt_profile_u voigt_profile_dgamma voigt_profile_dsigma voigt_profile_dx wright_omega wright_omega_u wright_omega_prime zeta_complex zeta_zero".split(
      " ",
    );
  const coverage = readFileSync(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  const gapText = readFileSync(
    new URL("../../tools/language_gaps/excel.txt", import.meta.url),
    "utf8",
  );
  const gaps = new Set(
    gapText
      .split("\n")
      .filter((line): boolean => !line.startsWith("#"))
      .join(" ")
      .split(/\s+/u),
  );
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const ids = new Set(metadata.functions.map((f): string => f.id));
  let implemented = 0;
  for (const name of assigned) {
    assert.ok(!gaps.has(name), name);
    if (name.startsWith("summary_")) {
      const row = coverage
        .split("\n")
        .find((line): boolean => line.startsWith(`| excel | ${name} |`));
      assert.ok(row, name);
      assert.match(row, /opaque mutable summary accumulator state/u);
      assert.match(row, /worksheet cells cannot retain/u);
      assert.ok(!ids.has(name.toUpperCase()), name);
    } else {
      assert.equal(typeof (extended as unknown as Record<string, unknown>)[name], "function", name);
      assert.ok(ids.has(name.toUpperCase()), name);
      implemented++;
    }
  }
  assert.equal(assigned.length, 31);
  assert.equal(implemented, 28);
});
