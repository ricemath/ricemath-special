import { call, engine, errorCell } from "./engine.ts";
import type { Cell } from "./measured.ts";

// Raw C exports use wasm32 pointers into the same memory as the numbered wrapper.
// Reserve all scratch storage before creating views: reserving can grow memory.
export function invoke(name: string, args: number[]): number {
  const fn = engine().exports[`rm_special_${name}`];
  if (typeof fn !== "function") throw errorCell("#VALUE!", `Unavailable export: ${name}`);
  return (fn as (...values: number[]) => number)(...args);
}

export function reserve(bytes: number): number {
  return engine().exports.rm_special_wasm_args(Math.ceil(bytes / 8)) >>> 0;
}

export function text(pointer: number, size = 160): string {
  const bytes = new Uint8Array(engine().exports.memory.buffer, pointer >>> 0, size);
  const end = bytes.indexOf(0);
  return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
}

export function check(code: number, detail = 0): void {
  if (code === 0) return;
  const kind = code & 255;
  const message = detail
    ? `${text(detail + 48, 32)}: ${text(detail + 80, 128)}`
    : "Invalid registry call";
  throw errorCell(kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!", message);
}

export function numeric(name: string, args: number[], count: number): number[] {
  return call((): number[] => {
    const out = reserve(count * 8);
    const detail = engine().exports.rm_special_wasm_detail_ptr() >>> 0;
    check(invoke(name, [...args, out, detail]), detail);
    return Array.from(new Float64Array(engine().exports.memory.buffer, out, count));
  });
}

export function measured(
  name: string,
  values: number[],
  deviations: number[],
  correlation?: number[][],
): Cell[][] {
  const n = values.length;
  if (
    correlation &&
    (correlation.length !== n || correlation.some((row): boolean => row.length !== n))
  )
    throw errorCell("#VALUE!", "correlation must be an n by n matrix");
  for (const sd of deviations as unknown[]) {
    if (sd !== undefined && sd !== null && sd !== "" && typeof sd !== "number")
      throw errorCell("#VALUE!", "std_dev must be a number or an empty cell");
  }
  const input = reserve((2 * n + n * n + 3 + n) * 8);
  const matrix = input + 16 * n;
  const out = matrix + 8 * n * n;
  const gradient = out + 24;
  const detail = engine().exports.rm_special_wasm_detail_ptr() >>> 0;
  const data = new Float64Array(engine().exports.memory.buffer, input, 2 * n);
  values.forEach((value, i): void => {
    data[2 * i] = value;
    data[2 * i + 1] = deviations[i] ?? 0;
  });
  if (correlation)
    new Float64Array(engine().exports.memory.buffer, matrix, n * n).set(correlation.flat());
  const args = correlation
    ? [input, matrix, out, gradient, detail]
    : [...values.map((_, i): number => input + i * 16), out, detail];
  const code = invoke(name, args);
  if ((code & 255) !== 8) check(code, detail);
  const result = new Float64Array(engine().exports.memory.buffer, out, 2);
  const note = new DataView(engine().exports.memory.buffer).getInt32(out + 16, true);
  const unavailable = (code & 255) === 8 || (note & 255) === 2;
  const message = code ? text(detail + 80, 128) : note ? text(invoke("note_text", [note])) : "";
  const na = errorCell("#N/A", message) as unknown as Cell;
  const row: Cell[] = unavailable ? [na, na, message] : [result[0] ?? 0, result[1] ?? 0, message];
  if (correlation)
    row.push(
      ...Array.from(new Float64Array(engine().exports.memory.buffer, gradient, n), (value): Cell =>
        !unavailable && Number.isFinite(value)
          ? value
          : (errorCell("#N/A", "derivative unavailable") as unknown as Cell),
      ),
    );
  return [row];
}

export function registryId(name: string): number {
  const bytes = new TextEncoder().encode(name);
  if (bytes.includes(0)) throw errorCell("#VALUE!", "name must not contain NUL");
  const out = reserve(bytes.length + 9);
  const pointer = out + 8;
  const buffer = new Uint8Array(engine().exports.memory.buffer, pointer, bytes.length + 1);
  buffer.set(bytes);
  buffer[bytes.length] = 0;
  check(invoke("function_id", [pointer, out]));
  return new DataView(engine().exports.memory.buffer).getInt32(out, true);
}

export function registryIndex(id: number): number {
  if (!Number.isInteger(id) || id < 0 || id >= invoke("function_count", []))
    throw errorCell("#NUM!", "function: invalid registry ID");
  return id;
}

export function batch(name: string, rows: number[][]): Cell[][] {
  const id = registryId(name);
  const arity = invoke("function_arity", [id]);
  if (
    !rows.length ||
    rows.some(
      (row): boolean => row.length !== arity || row.some((x): boolean => typeof x !== "number"),
    )
  )
    throw errorCell("#VALUE!", "inputs must have one row per call and one column per argument");
  const n = rows.length;
  const start = reserve(8 * n * (arity + 2) + 4 * (arity + 1));
  const out = start + 8 * n * arity;
  const status = out + 8 * n;
  const pointers = status + 8 * n;
  const outputPointer = pointers + 4 * arity;
  const columns = new Float64Array(engine().exports.memory.buffer, start, n * arity);
  const view = new DataView(engine().exports.memory.buffer);
  for (let c = 0; c < arity; c++) {
    view.setUint32(pointers + 4 * c, start + 8 * n * c, true);
    rows.forEach((row, r): void => {
      columns[c * n + r] = row[c] ?? 0;
    });
  }
  view.setUint32(outputPointer, out, true);
  check(invoke("call_batch", [id, n, arity, pointers, 1, outputPointer, status]));
  const values = new Float64Array(engine().exports.memory.buffer, out, n);
  const statuses = new Int32Array(engine().exports.memory.buffer, status, n);
  return Array.from(values, (value, i): Cell[] => {
    const status = statuses[i] ?? 0;
    const kind = status & 255;
    const cell = status
      ? (errorCell(
          kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!",
          `row ${String(i)}: status ${String(status)}`,
        ) as unknown as Cell)
      : value;
    return [cell, status];
  });
}
