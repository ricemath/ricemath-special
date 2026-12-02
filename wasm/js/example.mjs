import { readFileSync } from 'node:fs';
import { load, SpecialError } from './special.js';

const m = await load(readFileSync(process.argv[2]));
console.log(`gamma(4.5) = ${String(m.f64.gamma(4.5))}`);
console.log(`lnGamma(100) = ${String(m.f64.lnGamma(100))}`);
const e = m.f64.erf(0.5);
console.log(`erf(0.5) = ${String(e)}`);
console.log(`erfInv(erf(0.5)) = ${String(m.f64.erfInv(e))}`);
console.log(`gammaP(2.5, 1.5) = ${String(m.f64.gammaP(2.5, 1.5))}`);
console.log(`betaInc(2.5, 3.5, 0.4) = ${String(m.f64.betaInc(2.5, 3.5, 0.4))}`);
console.log(`f32.gamma(4.5) = ${m.f32.gamma(4.5).toPrecision(9)}`);
try {
  m.f64.gamma(-3);
} catch (error) {
  if (!(error instanceof SpecialError)) throw error;
  console.log(`gamma(-3): code ${error.code}, kindName ${error.kindName}`);
}
try {
  m.f64.gammaP(2.5, NaN);
} catch (error) {
  if (!(error instanceof SpecialError)) throw error;
  console.log(`gammaP(2.5, NaN): code ${error.code}, kindName ${error.kindName}, position ${error.position}, field ${error.field}, reason ${error.reason}`);
}
