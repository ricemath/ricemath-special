import assert from "node:assert/strict";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function fixture(): string {
  const path = mkdtempSync(join(tmpdir(), "ricemath-addin-"));
  cpSync(new URL("excel", root), join(path, "excel"), { recursive: true });
  return path;
}
function run(path: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(path, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 10000,
  });
}
await test("Given JSDoc, when checked, then 204 plain and 56 _U functions agree with the registration map", (): void => {
  const path = fixture();
  assert.equal(run(path, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(
    readFileSync(join(path, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; name: string; parameters: unknown[] }[];
  };
  const register = readFileSync(join(path, "excel/src/register.ts"), "utf8");
  const ids = [
    ...register.matchAll(
      /^  ([A-Z_0-9]+): (?:functions|airyBessel|zetaFunctions|extended)\.(\w+),$/gm,
    ),
  ];
  const plain = metadata.functions.filter((f) => !f.id.endsWith("_U"));
  const measured = metadata.functions.filter((f) => f.id.endsWith("_U"));
  assert.equal(plain.length, 204);
  assert.equal(measured.length, 56);
  assert.deepEqual(
    ids
      .filter((m): boolean => !m[1]?.endsWith("_U"))
      .map((m) => m[1])
      .sort(),
    plain.map((f) => f.id).sort(),
  );
  assert.deepEqual(
    ids
      .filter((m): boolean => Boolean(m[1]?.endsWith("_U")))
      .map((m) => m[1])
      .sort(),
    [
      "BOSE_EINSTEIN_U",
      "FERMI_DIRAC_U",
      "HYP1F1_U",
      "HYPERU_U",
      "LAMBERT_W0_U",
      "LAMBERT_WM1_U",
      "POLYLOG_U",
      "VOIGT_PROFILE_U",
      "WRIGHT_OMEGA_U",
    ],
  );
  // Each _U function sits beside a plain function and takes its inputs, then one deviation each.
  for (const f of measured) {
    const base = plain.find((p) => p.id === f.id.slice(0, -2));
    assert.ok(base, `${f.id} has a plain function`);
    assert.equal(f.parameters.length, 2 * base.parameters.length);
  }
  for (const match of ids) assert.equal(match[1], match[2]?.toUpperCase());
});
await test("Given changed or missing parameter text, when checked, then ERF is named", (): void => {
  const path = fixture();
  const source = join(path, "excel/src/functions.ts");
  const original = readFileSync(source, "utf8");
  for (const text of ["Changed description.", ""]) {
    writeFileSync(
      source,
      original.replace("@param x Dimensionless finite real number.", `@param x ${text}`),
    );
    const result = run(path, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /ERF/);
  }
  writeFileSync(source, original.replace("Computes the error function.", ""));
  assert.match(String(run(path, "functions-json", "--check").stderr), /ERF/);
});
await test("Given a manifest, when checked, then invalid namespace, resource and XML fail", (): void => {
  const path = fixture();
  const manifest = join(path, "excel/manifest.xml");
  const original = readFileSync(manifest, "utf8");
  assert.equal(run(path, "check-manifest").status, 0);
  for (const changed of [
    original.replace('DefaultValue="SPECIAL"', 'DefaultValue="WRONG"'),
    original.replace("/functions.json", "/missing.json"),
    original.replace("</OfficeApp>", "</Wrong>"),
    original.replace("0.1.2.0", "0.2.0.0"),
  ]) {
    writeFileSync(manifest, changed);
    assert.notEqual(run(path, "check-manifest").status, 0);
    assert.notEqual(run(path, "build", join(path, "dist")).status, 0);
  }
});

await test("Given sources, when built, then resources retain the wrapper layout", (): void => {
  const path = fixture();
  cpSync(new URL("wasm/js", root), join(path, "wasm/js"), { recursive: true });
  mkdirSync(join(path, "target/wasm"), { recursive: true });
  writeFileSync(join(path, "target/wasm/ricemath_special_wasm.wasm"), "module-copy-test");
  const result = run(path, "build", join(path, "dist"));
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "excel/src/zeta.js",
    "excel/src/extended.js",
    "excel/src/native.js",
    "wasm/js/special.js",
    "excel/src/ricemath_special_wasm.wasm",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "manifest.xml",
  ])
    assert.ok(existsSync(join(path, "dist", file)), file);
  assert.equal(
    readFileSync(join(path, "dist/excel/src/ricemath_special_wasm.wasm"), "utf8"),
    "module-copy-test",
  );
});
await test("Given Office readiness, when module fetch fails, then no function is associated", async (): Promise<void> => {
  let ready: (() => Promise<void>) | undefined;
  const original = globalThis.fetch;
  Object.assign(globalThis, {
    Office: {
      onReady: (callback: () => Promise<void>): void => {
        ready = callback;
      },
    },
    CustomFunctions: {
      associate: (): never => {
        throw new Error("Unexpected association");
      },
    },
    fetch: (): Promise<Response> => Promise.resolve(new Response(null, { status: 404 })),
  });
  try {
    await import("../src/register.ts");
    assert.ok(ready);
    await assert.rejects(ready(), /HTTP 404/);
  } finally {
    globalThis.fetch = original;
  }
});
