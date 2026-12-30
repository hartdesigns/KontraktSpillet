#!/usr/bin/env node
/* Test af sprogene (ekstraherer koden direkte fra index.html). Køres med: node test-sprog.mjs [evt. appens game.html] */
import { readFileSync } from 'fs';
const h = readFileSync(process.argv[2] || new URL('./index.html', import.meta.url), 'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
let fejl = 0;
const check = (navn, liste) => { console.log((liste.length ? 'FEJL ' : 'ok   ') + navn); liste.slice(0, 15).forEach(x => console.log('       ' + x)); if (liste.length) fejl++; };
const unesc = s => s.replace(/\\(.)/g, '$1');
const harTekst = s => /[a-zæøåäö]{2}/i.test(s);
/* Kører alt undtagen selve spilstarten på et valgt sprog */
function load(lang) {
  const warn = [], store = { 'kontraktkontoret-sprog': lang };
  const window = { localStorage: { getItem: k => store[k] ?? null, setItem: (k, v) => { store[k] = v; } }, matchMedia: () => ({ matches: false }), addEventListener() { } };
  const document = { documentElement: {}, addEventListener() { }, querySelector: () => null };
  const code = h.slice(0, h.indexOf('\nconst game = new Component'));
  const g = new Function('window', 'document', 'console', code + ';return { SPROG, LANG, T, FIRST, LAST, AGENDA, DAYS, SHOP, HELLO, SERVICES, WEEKS, DURATIONS, GIFTS, WEEKDAYS, PYNT, buildDay, makeMeeting, misspell, spellDiff };')(window, document, { warn: m => warn.push(m) });
  return { g, warn };
}
const da = load('da');
/* Alle tekster, der står direkte i T('…') eller T(x ? '…' : '…') */
const brugt = new Set();
for (const m of h.matchAll(/\bT\(((?:'(?:[^'\\\n]|\\.)*'|[^'()\n]|\([^'()\n]*\))*)/g)) for (const s of m[1].matchAll(/'((?:[^'\\]|\\.)*)'/g)) if (harTekst(s[1])) brugt.add(unesc(s[1]));
check('dansk kører uden oversættelse', da.warn);
for (const lang of Object.keys(da.g.SPROG)) {
  const { g, warn } = load(lang), dict = g.SPROG[lang];
  console.log(`--- ${lang}: ${Object.keys(dict).length} tekster`);
  check('alle tabeller er oversat', warn);
  check('alle tekster i skærmene er oversat', [...brugt].filter(s => !(s in dict)));
  const ph = s => (s.match(/\{\w\}/g) || []).sort().join();
  check('samme pladsholdere ({0}, {v}, {navn} …)', Object.entries(dict).filter(([a, b]) => ph(a.replace(/\{V\}/g, '{v}')) !== ph(b.replace(/\{V\}/g, '{v}')) || (a.match(/\{(navn|spell)\}/g) || []).sort().join() !== (b.match(/\{(navn|spell)\}/g) || []).sort().join()).map(x => x.join(' → ')));
  check('samme HTML-koder', Object.entries(dict).filter(([a, b]) => (a.match(/<[^>]+>/g) || []).join() !== (b.match(/<[^>]+>/g) || []).join()).map(x => x.join(' → ')));
  check('ingen tomme tekster', Object.entries(dict).filter(([, b]) => !b.trim()).map(x => x[0]));
  if (lang === 'no') check('ingen danske ord tilbage', Object.values(dict).filter(b => /(^|[^\p{L}])(af|hvad|uge|uger|ugen|meget|mig|dig|sig|nogle|noget|kunderne|chef|kaj|frikadelle|kanelsnegl\p{L}*|seddel|sedlen|efter at have|godkendt|stemplet er|arbejdsdag\p{L}*|farve|sprog|møde|mødet|“|”)(?=$|[^\p{L}])|[“”]/iu.test(b)));
  if (lang === 'sv') check('ingen danske eller norske ord tilbage', Object.values(dict).filter(b => /[æø“«»]|(^|[^\p{L}])(af|hvad|hva|uge|uger|uke|uker|ikke|jeg|og|meget|veldig|noget|noe|kunderne|kundene|sjef|kai|kanelsnegl\p{L}*|kanelsnurr\p{L}*|seddel|sedlen|godkendt|godkjent|stempel|stemplet|farve|farge|sprog|møde|hej då|papir)(?=$|[^\p{L}])/iu.test(b)));
  const nogle = [...g.FIRST, ...g.LAST];
  check('navne findes og kan staves forkert', nogle.length < 60 ? ['for få navne'] : nogle.filter(n => g.misspell(n) === n));
  const daarlig = new Set();
  for (let r = 0; r < 150; r++) for (let d = 1; d <= 20; d++) for (const c of g.buildDay(d, [])) {
    if (/undefined|\{\w+\}|(^|\|)null(\||$)/.test([c.hello, c.closer, c.t.typo ? c.typoLine : '', c.t.change ? c.changeLine : '', c.t.kaj ? c.kajLine : '', c.t.math ? c.mathLine : '', ...Object.values(c.correct)].map(String).join('|'))) daarlig.add('dag ' + d + ': ' + JSON.stringify(c).slice(0, 200));
    if (c.t.math && c.correct.price !== c.rate * g.WEEKS[c.correct.duration]) daarlig.add('dag ' + d + ': forkert pris');
    if (!g.SERVICES.some(s => s.id === c.correct.service) || !g.DURATIONS.includes(c.correct.duration)) daarlig.add('dag ' + d + ': ukendt valg');
  }
  check('150 gange 20 dage kan bygges og regnes rigtigt', [...daarlig]);
  check('en gave til hver ugedag', g.WEEKDAYS.filter(d => !g.GIFTS[d]));
  const kaj = []; for (let i = 0; i < 2000; i++) if (/Ka[ij]/.test(JSON.stringify(g.makeMeeting(true)))) kaj.push('Kaj nævnt');
  check('Kaj nævnes ikke i møder, når han har fri', kaj);
}
console.log(fejl ? '\n' + fejl + ' FEJL' : '\nALLE SPROG ER I ORDEN');
process.exit(fejl ? 1 : 0);
