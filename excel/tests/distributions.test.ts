import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as worksheet from "../src/functions.ts";

const path = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(path, "RICEMATH_SPECIAL_WASM must name the built module");
setEngine(await load(readFileSync(path)));

const three = new Set([
  "gamma_dist_cdf",
  "gamma_dist_sf",
  "gamma_dist_quantile",
  "f_quantile",
  "f_quantile_upper",
  "binomial_sf",
  "neg_binomial_cdf",
]);

await test("Given tests/data/distributions/distributions.tsv, when each row runs through the add-in code, then it meets its tolerance and each invalid row is #NUM!", (): void => {
  const table = worksheet as unknown as Record<string, (...v: number[]) => number>;
  const text = readFileSync(
    new URL("../../tests/data/distributions/distributions.tsv", import.meta.url),
    "utf8",
  );
  const lines = text
    .split("\n")
    .filter((l) => l !== "" && !l.startsWith("#") && !l.startsWith("function\t"));
  const seen = new Set<string>();
  let bad = 0;
  for (const line of lines) {
    const f = line.split("\t");
    const name = f[0] ?? "";
    const run = table[name];
    assert.ok(run, `No function ${name}`);
    const args = f.slice(1, three.has(name) ? 4 : 3).map((s) => (s === "-" ? 0.5 : Number(s)));
    let got = 0;
    let failed = false;
    try {
      got = run(...args);
    } catch (error) {
      assert.equal((error as Error).name, "#NUM!", line);
      failed = true;
    }
    if (f[7] !== "-") {
      if (!failed) bad += 1;
      continue;
    }
    if (failed) {
      bad += 1;
      continue;
    }
    const want = Number(f[4]);
    const err = want === 0 ? Math.abs(got) : Math.abs((got - want) / want);
    if (!(err <= Number(f[6]))) bad += 1;
    seen.add(name);
  }
  assert.equal(bad, 0);
  assert.equal(seen.size, 16);
});
