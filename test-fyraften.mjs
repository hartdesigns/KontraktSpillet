#!/usr/bin/env node
/* Test af fyraften kl. 16 (ekstraherer koden direkte fra index.html). Køres med: node test-fyraften.mjs [evt. appens game.html] */
import { readFileSync } from 'fs';
const h = readFileSync(process.argv[2] || new URL('./index.html', import.meta.url), 'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
const code = h.slice(0, h.indexOf('\nconst game = new Component'));
let fejl = 0;
const check = (navn, ok) => { console.log((ok ? 'ok   ' : 'FEJL ') + navn); if (!ok) fejl++; };
for (const lang of ['da', 'no', 'sv']) {
  const store = { 'kontraktkontoret-sprog': lang };
  const window = { localStorage: { getItem: k => store[k] ?? null, setItem: (k, v) => { store[k] = v; }, removeItem: k => { delete store[k]; } }, matchMedia: () => ({ matches: false }), addEventListener() { } };
  const document = { documentElement: {}, addEventListener() { }, querySelector: () => null };
  const { Component, DAY_MIN, T } = new Function('window', 'document', 'setInterval', 'scheduleRender', code + ';return { Component, DAY_MIN, T };')(window, document, () => 0, () => { });
  /* Klokken er 16, og kunde nr. "betjent" er lige blevet færdig */
  const dag = (betjent, stars) => {
    const g = new Component({});
    g.sfx = () => { }; g.later = () => { };
    g.startDay(18, 0);
    const c = g.state.customers;
    const n = betjent === 'alle' ? c.length : betjent;
    g.setState({ screen: 'review', idx: n - 1, clock: DAY_MIN, dayStars: n * stars, results: c.slice(0, n).map(x => ({ navn: x.navn, stars, ok: stars > 0, tries: stars === 3 ? 1 : 2 })) });
    g.next();
    return { v: g.renderVals(), s: g.state };
  };
  let d = dag('alle', 3);
  check(lang + ': alle betjent kl. 16 giver ingen besked om kunder, der gik hjem', d.v.isDone && !d.v.timeUpText && d.v.doneTitle === T('Dagen er klaret!'));
  check(lang + ': alle betjent perfekt kl. 16 giver skiltet, men ingen bonus for tidlig fyraften', d.s.award && !d.v.bonusText);
  d = dag('alle', 1);
  check(lang + ': alle betjent, men for få stjerner', !d.v.timeUpText && d.v.doneTitle === T('Næsten! Prøv igen'));
  d = dag(2, 3);
  check(lang + ': kunder, der ikke blev betjent, giver stadig beskeden', !!d.v.timeUpText && d.s.results.length === d.s.customers.length && d.s.results.filter(r => r.missed).length === d.s.customers.length - 2);
}
process.exit(fejl ? 1 : 0);
