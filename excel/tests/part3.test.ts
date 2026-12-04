import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(path, "RICEMATH_SPECIAL_WASM must name the built module");
const special = await load(readFileSync(path));
setEngine(special);
const bound: Record<string, (...args: number[]) => number> = functions;
const cases: [string, string, number[][]][] = [
  [
    "beta_inc_c",
    "betaIncC",
    [
      [2, 3, 0.4],
      [1, 2, 0],
    ],
  ],
  [
    "student_t_cdf",
    "studentTCdf",
    [
      [3, -2],
      [4, 0],
    ],
  ],
  [
    "f_cdf",
    "fCdf",
    [
      [2, 3, 0],
      [4, 5, 2],
    ],
  ],
  [
    "f_sf",
    "fSf",
    [
      [2, 3, 0],
      [4, 5, 2],
    ],
  ],
  [
    "binomial_cdf",
    "binomialCdf",
    [
      [2, 5, 0.3],
      [0, 4, 1],
    ],
  ],
  [
    "beta_inc_inv",
    "betaIncInv",
    [
      [2, 3, 0.4],
      [1, 2, 1],
    ],
  ],
  [
    "expint_en",
    "expintEn",
    [
      [0, 2],
      [3, 0],
    ],
  ],
  ["expint_e1", "expintE1", [[0.5], [2]]],
  [
    "gamma_p",
    "gammaP",
    [
      [2, 0],
      [3, 2],
    ],
  ],
  [
    "gamma_q",
    "gammaQ",
    [
      [2, 0],
      [3, 2],
    ],
  ],
  [
    "gamma_p_inv",
    "gammaPInv",
    [
      [2, 0],
      [3, 0.4],
    ],
  ],
  [
    "gamma_q_inv",
    "gammaQInv",
    [
      [2, 1],
      [3, 0.4],
    ],
  ],
  ["digamma", "digamma", [[-0.5], [2]]],
  ["trigamma", "trigamma", [[-0.5], [2]]],
  [
    "polygamma",
    "polygamma",
    [
      [0, -0.5],
      [64, 2],
    ],
  ],
  [
    "hurwitz_zeta",
    "hurwitzZeta",
    [
      [2, 1],
      [3, 0.5],
    ],
  ],
  ["zeta", "zeta", [[-2], [2]]],
  ["zetac", "zetac", [[-2], [100]]],
  ["dilog", "dilog", [[-0], [1]]],
  ["dirichlet_eta", "dirichletEta", [[0], [1]]],
];
await test("Given two valid inputs per function, when called, then wrapper bits match", (): void => {
  for (const [name, member, inputs] of cases) {
    const fn = bound[name];
    assert.ok(fn, `missing custom function ${name}`);
    const wrapper = (special.f64 as unknown as typeof bound)[member];
    assert.ok(wrapper, member);
    for (const args of inputs) assert.ok(Object.is(fn(...args), wrapper(...args)), name);
  }
});
await test("Given invalid inputs in each module, when called, then Excel NUM errors result", (): void => {
  for (const [name, args] of [
    ["beta_inc_c", [0, 2, 0.5]],
    ["beta_inc_inv", [2, 3, -1]],
    ["gamma_p", [2, -0]],
    ["gamma_q_inv", [2, 0]],
    ["digamma", [0]],
  ] as [string, number[]][]) {
    assert.throws((): unknown => bound[name]?.(...args), { name: "#NUM!" }, name);
  }
});
await test("Given invalid integer orders, when called, then they fail before the wasm call", (): void => {
  for (const name of ["polygamma", "expint_en"]) {
    for (const n of [NaN, Infinity, -1, 0.5, 4294967296, name === "polygamma" ? 65 : 1001]) {
      assert.throws((): unknown => bound[name]?.(n, 1), { name: "#NUM!", message: /n/ });
    }
  }
});
