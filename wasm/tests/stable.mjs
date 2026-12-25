import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, SpecialError } from '../js/special.js';

// Replays tests/data/stable.dat (f64) and stable_f32.dat (f32) in place, with the tolerance of tests/stable.rs.
try {
  const m = await load(await readFile(process.argv[2]));
  const members = {
    log1pexp: 'log1pexp', log1mexp: 'log1mexp', logaddexp: 'logaddexp', logsubexp: 'logsubexp',
    logit: 'logit', expit: 'expit', log_expit: 'logExpit', xlogy: 'xlogy', xlog1py: 'xlog1py',
    entr: 'entr', rel_entr: 'relEntr', sinc: 'sinc', sinc_pi: 'sincPi', cosm1: 'cosm1',
    exprel: 'exprel', powm1: 'powm1', sqrt1pm1: 'sqrt1pm1', log1pmx: 'log1pmx', hypot3: 'hypot3',
  };
  const number = (text) => (text === 'inf' ? Infinity : text === '-inf' ? -Infinity : Number(text));
  async function replay(file, f, eps, tiny, minRows) {
    const lines = (await readFile(new URL(`../../tests/data/${file}`, import.meta.url), 'utf8')).split('\n')
      .filter((l) => l !== '' && !l.startsWith('#') && !l.startsWith('function\t'));
    let bad = 0;
    for (const line of lines) {
      const [name, argText, want] = line.split('\t');
      const args = argText.split(',').map(number);
      let got;
      let failed = false;
      try {
        got = name === 'logsumexp' ? f.logsumexp(args) : f[members[name]](...args);
      } catch (e) {
        assert.ok(e instanceof SpecialError, `${line}: ${e}`);
        failed = true;
      }
      if (want === 'ERR') { if (!failed) bad++; continue; }
      if (failed) { bad++; continue; }
      const w = number(want);
      const scale = ['logsumexp', 'logaddexp', 'logsubexp'].includes(name) ? Math.max(...args.map(Math.abs)) : 0;
      if (Number.isNaN(w)) { if (!Number.isNaN(got)) bad++; }
      else if (!Number.isFinite(w) || !Number.isFinite(got)) { if (got !== w) bad++; }
      else if (Math.abs(got - w) > 2 * eps * Math.abs(w) + tiny * eps + eps * scale) { bad++; }
    }
    assert.equal(bad, 0, `${file}: rows out of tolerance`);
    assert.ok(lines.length >= minRows, `${file}: ${lines.length} rows`);
  }
  await replay('stable.dat', m.f64, 2 ** -52, 2 ** -1022, 3000);
  await replay('stable_f32.dat', m.f32, 2 ** -23, 2 ** -126, 2000);
  // One invalid input: logit(2) is an error that names p.
  assert.throws(() => m.f64.logit(2), (e) => e instanceof SpecialError && e.field === 'p');
  const w = m.f64.logsumexpWeighted([0, 0], [1, -3]);
  assert.ok(Math.abs(w.log - Math.LN2) < 1e-15 && w.sign === -1);
  assert.equal(m.f64.logsumexp([]), -Infinity);
  console.log('stable replay ok');
} catch (error) {
  console.error(`stable replay failed: ${error.message}`);
  process.exitCode = 1;
}
