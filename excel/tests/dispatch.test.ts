import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { KIND, load, SpecialError } from "../../wasm/js/special.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { dawson, erf, erfc, erfcx } from "../src/functions.ts";

await test("engine rejects calls before initialization", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const path = process.env.RICEMATH_SPECIAL_WASM;
assert.ok(path, "RICEMATH_SPECIAL_WASM must name the built module");
const special = await load(await readFile(path));
setEngine(special);

await test("four custom functions equal f64 wrapper bits", (): void => {
  for (const fn of [erf, erfc, erfcx, dawson]) {
    const member = special.f64[fn.name as "erf" | "erfc" | "erfcx" | "dawson"];
    for (const x of [-26, -6.5, -1, -0, 0, 0.5, 1, 6.5, 26, 1e100]) {
      assert.ok(Object.is(fn(x), member(x)), `${fn.name}(${String(x)})`);
    }
  }
});

await test("invalid input maps to NUM and names x", (): void => {
  for (const fn of [erf, erfc, erfcx, dawson]) {
    for (const x of [NaN, Infinity, -Infinity]) {
      assert.throws((): number => fn(x), { name: "#NUM!", message: /x/ });
    }
  }
});

await test("SpecialError kinds map and other exceptions pass through", (): void => {
  for (const kind of [
    KIND.INVALID_INPUT,
    KIND.NO_VALUE,
    KIND.NO_CONVERGENCE,
    KIND.NULL_POINTER,
    KIND.PANIC,
    KIND.UNKNOWN_ERROR,
    KIND.BAD_CALL,
  ]) {
    const code = kind === KIND.INVALID_INPUT || kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): never =>
        call((): never => {
          throw new SpecialError(kind, "failure", "x", "outside domain");
        }),
      { name: code, message: /x.*outside domain/ },
    );
  }
  const original = new Error("original");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});

await test("error factory receives Excel code and input detail", (): void => {
  const mapped = new Error("custom error");
  setErrorFactory((code, message): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /x/);
    return mapped;
  });
  try {
    assert.throws(
      (): number => erf(NaN),
      (error: unknown): boolean => error === mapped,
    );
  } finally {
    setErrorFactory((code, message): Error => Object.assign(new Error(message), { name: code }));
  }
});
