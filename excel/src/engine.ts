import { KIND, SpecialError } from "../../wasm/js/special.js";
import type { Special } from "../../wasm/js/special.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let currentEngine: Special | undefined;
let errorFactory: ErrorFactory = (code, message): Error =>
  Object.assign(new Error(message), { name: code });

export function setEngine(value: Special): void {
  currentEngine = value;
}

export function engine(): Special {
  if (!currentEngine) throw new Error("Excel engine is not initialized");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function errorCell(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof SpecialError)) throw error;
    const code =
      error.kind === KIND.INVALID_INPUT || error.kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
