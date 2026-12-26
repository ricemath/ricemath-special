import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SpecialError } from '../js/special.js';

// Replays tests/data/distributions/distributions.tsv (read in place) with the tolerance of each row,
// as tests/distributions.rs does, and tests invalid input.
try {
  const m = await load(await readFile(process.argv[2]));
  const members = {
    chi2_cdf: 'chi2Cdf', chi2_sf: 'chi2Sf', chi_square_quantile: 'chiSquareQuantile',
    chi_square_quantile_upper: 'chiSquareQuantileUpper', gamma_dist_cdf: 'gammaDistCdf',
    gamma_dist_sf: 'gammaDistSf', gamma_dist_quantile: 'gammaDistQuantile', poisson_cdf: 'poissonCdf',
    poisson_sf: 'poissonSf', student_t_sf: 'studentTSf', student_t_ppf: 'studentTPpf',
    student_t_two_sided_quantile: 'studentTTwoSidedQuantile', f_quantile: 'fQuantile',
    f_quantile_upper: 'fQuantileUpper', binomial_sf: 'binomialSf', neg_binomial_cdf: 'negBinomialCdf',
  };
  const arity = (n) => (['gamma_dist_cdf', 'gamma_dist_sf', 'gamma_dist_quantile', 'f_quantile',
    'f_quantile_upper', 'binomial_sf', 'neg_binomial_cdf'].includes(n) ? 3 : 2);
  const text = await readFile(new URL('../../tests/data/distributions/distributions.tsv', import.meta.url), 'utf8');
  const lines = text.split('\n').filter((l) => l !== '' && !l.startsWith('#') && !l.startsWith('function\t'));
  const seen = new Set();
  let bad = 0;
  for (const line of lines) {
    const f = line.split('\t');
    const args = f.slice(1, 1 + arity(f[0])).map((s) => (s === '-' ? 0.5 : Number(s)));
    let got;
    let error = null;
    try {
      got = m.f64[members[f[0]]](...args);
    } catch (e) {
      assert.ok(e instanceof SpecialError, `${line}: ${e}`);
      error = e;
    }
    if (f[7] !== '-') {
      if (!error || error.field !== f[7].replace('InvalidInput_', '')) bad++;
      continue;
    }
    if (error) { bad++; continue; }
    const want = Number(f[4]);
    const err = want === 0 ? Math.abs(got) : Math.abs((got - want) / want);
    if (!(err <= Number(f[6]))) bad++;
    seen.add(f[0]);
  }
  assert.equal(bad, 0, `${bad} rows out of tolerance`);
  assert.equal(seen.size, 16);
  // One invalid input: chi2Cdf with k = 0 is an error that names k.
  assert.throws(() => m.f64.chi2Cdf(1, 0), (e) => e instanceof SpecialError && e.field === 'k');
  assert.throws(() => m.f64.studentTPpf(1, 5), (e) => e instanceof SpecialError);
  assert.equal(m.f64.studentTPpf(0.5, 7), 0);
  console.log('distributions replay ok');
} catch (error) {
  console.error(`distributions replay failed: ${error.message}`);
  process.exitCode = 1;
}
