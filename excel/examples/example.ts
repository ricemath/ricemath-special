import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/special.js";
import { call, setEngine } from "../src/engine.ts";
import { beta_inc, erf, gamma, gamma_p, zeta } from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts module.wasm");
const special = await load(readFileSync(path));
setEngine(special);

const rows: [string, () => unknown][] = [
  ["=SPECIAL.GAMMA(4.5)", (): number => gamma(4.5)],
  ["=SPECIAL.ERF(0.5)", (): number => erf(0.5)],
  ["=SPECIAL.GAMMA_P(2.5,1.5)", (): number => gamma_p(2.5, 1.5)],
  ["=SPECIAL.BETA_INC(2.5,3.5,0.4)", (): number => beta_inc(2.5, 3.5, 0.4)],
  ["=SPECIAL.ZETA(2)", (): number => zeta(2)],
  ["=SPECIAL.GAMMA(-3)", (): number => gamma(-3)],
  // Exercise the same Excel error adapter with a deliberately malformed engine call.
  [
    "Engine bad call (diagnostic)",
    (): unknown => call((): Float64Array => special.f64.call("gamma", [])),
  ],
];

console.log("Formula / diagnostic | Cell value (12 significant digits)");
for (const [formula, evaluate] of rows) {
  try {
    const value = evaluate();
    if (typeof value !== "number") throw new Error("Expected a scalar result");
    console.log(`${formula} | ${value.toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !["#NUM!", "#VALUE!"].includes(error.name)) throw error;
    console.log(`${formula} | ${error.name}: ${error.message}`);
  }
}
