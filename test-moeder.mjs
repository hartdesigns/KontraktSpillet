#!/usr/bin/env node
/* Test af møde-emnerne (ekstraherer koden direkte fra index.html). Køres med: node test-moeder.mjs */
import { readFileSync } from 'fs';
const h = readFileSync(new URL('./index.html', import.meta.url), 'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
const code = h.slice(h.indexOf('const AGENDA'), h.indexOf('const MEETING_START'));
const store = {};
const window = { localStorage: { getItem: k => store[k] ?? null, setItem: (k, v) => { store[k] = v; } } };
const G = new Function('window', 'const pick = l => l[Math.floor(Math.random() * l.length)];' + code + ';return { AGENDA, MEETING_OPEN, MEETING_END, MEETING_END_BOARD, makeMeeting };')(window);
let fejl = 0;
const check = (navn, ok) => { console.log((ok ? 'ok   ' : 'FEJL ') + navn); if (!ok) fejl++; };
const votes = G.AGENDA.filter(a => a[2]), talk = G.AGENDA.filter(a => !a[2]);
console.log(`${votes.length} afstemninger, ${talk.length} andre emner, ${G.MEETING_OPEN.length}/${G.MEETING_END.length}/${G.MEETING_END_BOARD.length} åbninger/slutninger/referater`);
const alle = G.AGENDA.map(a => a[0]).concat(G.MEETING_OPEN, G.MEETING_END, G.MEETING_END_BOARD);
check('alle overskrifter og replikker er forskellige', new Set(alle).size === alle.length);
check('hver afstemning har tre forslag med svar', votes.every(a => a[2].length === 3 && a[2].every(c => c.length === 2 && c[0] && c[1])));
let gentag = 0, form = 0;
const rounds = Math.min(votes.length, Math.floor(talk.length / 2));
for (let r = 0; r < 500; r++) {
  delete store['kontraktkontoret-moeder'];
  const set = new Set();
  for (let i = 0; i < rounds; i++) {
    const m = G.makeMeeting();
    if (m.points.length !== 3 || m.points.filter(p => p[2]).length !== 1 || !m.open || !m.close || !m.closeSub) form++;
    m.points.forEach(p => { if (set.has(p[0])) gentag++; set.add(p[0]); });
  }
}
check('altid én afstemning og to andre emner', form === 0);
check(`ingen emner går igen i ${rounds} møder i træk`, gentag === 0);
let naer = 0, kaj = 0, prev = [];
for (let i = 0; i < 5000; i++) {
  const off = i % 7 === 0, m = G.makeMeeting(off), t = m.points.map(p => p[0]);
  if (t.some(x => prev.flat().includes(x))) naer++;
  prev = prev.concat([t]).slice(-10);
  if (off && /Kaj/.test(JSON.stringify(m))) kaj++;
}
check('heller ikke bagefter: mindst 10 møder imellem samme emne', naer === 0);
check('Kaj nævnes ikke, når han har fri', kaj === 0);
store['kontraktkontoret-moeder'] = '{ødelagt';
check('ødelagt gemt liste vælter ikke mødet', G.makeMeeting().points.length === 3);
process.exit(fejl ? 1 : 0);
