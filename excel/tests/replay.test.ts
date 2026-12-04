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
setEngine(await load(readFileSync(wasm)));
const bound: Record<string, (...args: number[]) => number> = functions;

await test("Given all fixtures, when bound functions replay, then bits and Excel errors match", (): void => {
  assert.equal(Object.keys(bound).length, 24, "all part 2 functions exist");
  const native = results(readFileSync(path, "utf8"));
  const extra = results(
    execFileSync("target/debug/examples/fixture_results", ["--extra"], { encoding: "utf8" }),
  );
  let replayed = 0;
  let unbound = 0;
  const seen = new Map<string, number>();
  for (const row of [...native, ...extra]) {
    if (row.precision !== "f64") continue;
    const fn = bound[row.name ?? ""];
    if (!fn) {
      unbound++;
      continue;
    }
    const args = row.args === "-" ? [] : (row.args ?? "").split(",").map(fromBits);
    if (row.status === "0") {
      assert.notEqual(row.value, "-", row.row);
      assert.ok(Object.is(fn(...args), fromBits(row.value ?? "")), row.row);
    } else {
      const kind = Number(row.status) & 255;
      assert.equal(row.value, "-", row.row);
      assert.throws(
        (): number => fn(...args),
        { name: kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!" },
        row.row,
      );
    }
    replayed++;
    seen.set(row.name ?? "", (seen.get(row.name ?? "") ?? 0) + 1);
  }
  const rows = fixtures().filter((row): boolean => row.precision === "f64");
  for (const name of Object.keys(bound)) {
    assert.equal(seen.get(name), rows.filter((row): boolean => row.function === name).length, name);
    assert.ok(seen.get(name), `${name} has fixture coverage`);
  }
  console.log(
    `Excel replay: ${String(replayed)} f64 R rows; ${String(unbound)} unbound R rows; ${String(rows.filter((row): boolean => !bound[row.function ?? ""]).length)} unbound fixture rows`,
  );
});

await test("Given missing results, when replay starts, then it fails without skipping", (): void => {
  const env = { ...process.env };
  delete env.RICEMATH_SPECIAL_RESULTS;
  assert.throws(
    (): Buffer =>
      execFileSync(process.execPath, ["--experimental-strip-types", import.meta.filename], {
        env,
        stdio: "pipe",
      }),
    (error: unknown): boolean =>
      error instanceof Error &&
      "stderr" in error &&
      String(error.stderr).includes("RICEMATH_SPECIAL_RESULTS must name native fixture results"),
  );
});

await test("Given absent result bits, when parsing an error, then dash stays absent", (): void => {
  assert.equal(results("R\tf64\tgamma\trow\t0000000000000000\t2\t-\t-\nEND 1")[0]?.value, "-");
  assert.ok(Object.is(fromBits("8000000000000000"), -0));
  assert.throws((): number => fromBits("-"));
});
