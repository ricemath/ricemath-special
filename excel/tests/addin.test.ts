import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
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
await test("Given JSDoc, when checked, then 44 functions and the registration map agree", (): void => {
  const path = fixture();
  assert.equal(run(path, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(
    readFileSync(join(path, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; name: string }[];
  };
  const register = readFileSync(join(path, "excel/src/register.ts"), "utf8");
  const ids = [...register.matchAll(/^  ([A-Z_0-9]+): functions\.(\w+),$/gm)];
  assert.equal(metadata.functions.length, 44);
  assert.deepEqual(ids.map((m) => m[1]).sort(), metadata.functions.map((f) => f.id).sort());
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
    original.replace("0.1.0.0", "0.2.0.0"),
  ]) {
    writeFileSync(manifest, changed);
    assert.notEqual(run(path, "check-manifest").status, 0);
  }
});
