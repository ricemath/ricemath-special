import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/special.js";
import { setEngine } from "../src/engine.ts";
import * as worksheet from "../src/functions.ts";

const path = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(path, "RICEMATH_SPECIAL_WASM must name the built module");
setEngine(await load(readFileSync(path)));

const number = (text: string): number =>
  text === "inf" ? Infinity : text === "-inf" ? -Infinity : Number(text);

await test("Given tests/data/stable.dat, when each row runs through the add-in code, then it is within 2 eps and each ERR row is #NUM!", (): void => {
  const table = worksheet as unknown as Record<string, (...v: unknown[]) => unknown>;
  const lines = readFileSync(new URL("../../tests/data/stable.dat", import.meta.url), "utf8")
    .split("\n")
    .filter((l) => l !== "" && !l.startsWith("#") && !l.startsWith("function\t"));
  assert.ok(lines.length >= 3000);
  let bad = 0;
  for (const line of lines) {
    const [name = "", argText = "", want = ""] = line.split("\t");
    const args = argText.split(",").map(number);
    let got: unknown;
    let failed = false;
    try {
      const run = table[name];
      assert.ok(run, `No function ${name}`);
      got = name === "logsumexp" ? run(args.map((a) => [a])) : run(...args);
    } catch (error) {
      assert.equal((error as Error).name, "#NUM!", line);
      failed = true;
    }
    if (want === "ERR") {
      if (!failed) bad += 1;
      continue;
    }
    const w = number(want);
    const y = got as number;
    const eps = 2 ** -52;
    const scale = ["logsumexp", "logaddexp", "logsubexp"].includes(name)
      ? Math.max(...args.map(Math.abs))
      : 0;
    if (failed) bad += 1;
    else if (Number.isNaN(w)) bad += Number.isNaN(y) ? 0 : 1;
    else if (!Number.isFinite(w) || !Number.isFinite(y)) bad += y === w ? 0 : 1;
    else if (Math.abs(y - w) > 2 * eps * Math.abs(w) + 2 ** -1022 * eps + eps * scale) bad += 1;
  }
  assert.equal(bad, 0);
});

await test("Given the range examples of the page, when run, then the cells match", (): void => {
  const document = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
  assert.match(document, /SPECIAL\.LOGSUMEXP\(A1:A3\).* \| 1001\.09861229/u);
  const one = worksheet.logsumexp([[1000], [1000], [1000]]);
  assert.equal(one.toPrecision(12), "1001.09861229");
  assert.deepEqual(worksheet.logsumexp_weighted([[0], [0]], [[1], [-3]]), [[Math.log(2), -1]]);
});

await test("Given a text cell or unequal ranges, when called, then the add-in code fails with a named error", (): void => {
  assert.throws((): number => worksheet.logsumexp([["a" as unknown as number]]), {
    name: "#VALUE!",
  });
  assert.throws((): number[][] => worksheet.logsumexp_weighted([[1]], [[1], [2]]), {
    name: "#NUM!",
    message: /weights/,
  });
  assert.throws((): number => worksheet.logit(2), { name: "#NUM!", message: /p/ });
});
