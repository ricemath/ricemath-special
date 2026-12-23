import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

export function fromBits(hex: string): number {
  assert.match(hex, /^[0-9a-f]{16}$/);
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

export function results(text: string): Record<string, string>[] {
  const lines = text.trim().split("\n");
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines.map((line) => {
    assert.ok(line.startsWith("R\t"));
    const cells = line.split("\t");
    assert.equal(cells.length, 8);
    return Object.fromEntries(
      ["tag", "precision", "name", "row", "args", "status", "value", "field"].map(
        (key, i): [string, string] => [key, cells[i] ?? ""],
      ),
    );
  });
}

export function fixtures(): Record<string, string>[] {
  const root = new URL("../../../tests/", import.meta.url);
  return ["fixtures", "data", "data/struve"].flatMap((dir) =>
    readdirSync(new URL(`${dir}/`, root))
      // tests/uncertain_u.rs replays uncertain_reference.tsv; it holds derivative rows, not core calls.
      .filter((file): boolean => file.endsWith(".tsv") && file !== "uncertain_reference.tsv")
      .flatMap((file) => {
        const lines = readFileSync(new URL(`${dir}/${file}`, root), "utf8")
          .trim()
          .split("\n")
          .filter((line): boolean => !line.startsWith("#"));
        const header = lines[0]?.startsWith("function\t")
          ? lines.shift()?.split("\t")
          : `function a1 a2 ${lines[0]?.split("\t").length === 9 ? "a3 " : ""}o scale k x error`.split(
              " ",
            );
        assert.ok(header);
        return lines.map((line, i) => ({
          ...Object.fromEntries(
            header.map((key, j): [string, string] => [key, line.split("\t")[j] ?? ""]),
          ),
          row: `${file}:${String(i)}`,
          precision: file.includes("_f32") ? "f32" : "f64",
        }));
      }),
  );
}
