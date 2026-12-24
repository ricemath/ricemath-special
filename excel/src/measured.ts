import { call, engine, errorCell } from "./engine.ts";

/** One cell of a _U result row. */
export type Cell = number | string;
interface MeasuredResult {
  value: number;
  stdDev: number;
  warnings: { kind: string; input: string }[];
  unavailable: string[];
}
type Measure = (...args: { value: number; stdDev: number }[]) => MeasuredResult;

// An empty standard deviation cell counts as 0; any other nonnumber is a bad value.
function deviation(cell: unknown): number {
  if (cell === undefined || cell === null || cell === "") return 0;
  if (typeof cell === "number") return cell;
  throw errorCell("#VALUE!", "std_dev must be a number or an empty cell");
}

/**
 * Calls the measured form of a function and builds the row: value, std_dev, note.
 * An unavailable output has #N/A in the first two cells and the reason in the note cell.
 * A refused call raises the add-in error for bad input with the reason in its text.
 */
export function measuredRow(member: string, values: number[], deviations: unknown[]): Cell[][] {
  const stdDevs = deviations.map(deviation);
  return call((): Cell[][] => {
    const f = (engine().f64 as unknown as Record<string, Measure>)[member];
    if (!f) throw errorCell("#VALUE!", `unknown function ${member}`);
    const r = f(...values.map((value, i) => ({ value, stdDev: stdDevs[i] ?? 0 })));
    const reason = r.unavailable[0];
    if (reason !== undefined) {
      const na = errorCell("#N/A", reason) as unknown as Cell;
      return [[na, na, reason]];
    }
    const warning = r.warnings[0];
    return [[r.value, r.stdDev, warning ? `near_limit: ${warning.input}` : ""]];
  });
}
