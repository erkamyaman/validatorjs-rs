// Extra inputs for `rust-anything record --inputs`: every validator on strings from every other
// validator's tests, every locale of the locale-taking validators, option combinations, and
// mutations. Deterministic (seeded). Usage: node gen_inputs.mjs <validator.js root> <test-inputs.jsonl> <out>
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';

const [root, testInputs, outFile] = process.argv.slice(2);
const require = createRequire(path.join(path.resolve(root), 'x.js'));
const v = require('./index.js');
const src = (f) => fs.readFileSync(path.join(root, 'src/lib', f), 'utf8');

let seed = 0x9e3779b9;
function rand() {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = (a) => a[Math.floor(rand() * a.length)];
function sample(a, n) {
  if (a.length <= n) return a.slice();
  const c = a.slice();
  for (let i = 0; i < n; i++) {
    const j = i + Math.floor(rand() * (c.length - i));
    [c[i], c[j]] = [c[j], c[i]];
  }
  return c.slice(0, n);
}

const calls = fs.readFileSync(testInputs, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
const byFn = new Map();
for (const c of calls) {
  if (!byFn.has(c.fn)) byFn.set(c.fn, []);
  byFn.get(c.fn).push(c.args);
}
const isStr = (x) => typeof x === 'string';
const pool = [...new Set(calls.map((c) => c.args[0]).filter(isStr))];

const special = [
  '', ' ', '\t', '\n', 'a\n', '\na', ' a ', ' ', ' ', '﻿', '　', '᠎', '​',
  '٣', '０１２', '１２３４５', 'ß', 'İ', 'ı', 'ǅ', 'ſ', 'K', 'é', 'é', '😀', 'a😀b', '\ud83d', 'a\udc00b',
  'ＡＢＣ', 'ｱｲｳ', '0', '-0', '+0', '00', '1e3', '0x1F', '0b11', '0o7', '.5', '5.', '1,000', '1.000,5',
  'NaN', 'Infinity', '-Infinity', 'true', 'false', 'null', 'undefined', '[]', '{}', '"a"', '{"a":1}',
  'a'.repeat(300), '1'.repeat(40), 'A1b2C3d4', 'abc', 'ABC', 'Abc', 'abc123', '123', '-123', '+123',
  '12.34', '-12.34', '1_000', 'foo@bar.com', 'http://example.com', '127.0.0.1', '::1', '2001:db8::1',
  '2026-12-06', '2026-12-06T10:00:00Z', '10:30', '23:59:59', '#fff', 'rgb(0,0,0)', 'hsl(0,0%,0%)',
  'd41d8cd98f00b204e9800998ecf8427e', '507f1f77bcf86cd799439011', '<a href="x">&</a>', "it's",
  'abc\u0000def', '\u001f\u007f', 'AbC dEf', 'camelCase', 'snake_case', 'kebab-case',
];

const swaps = ['0', '1', '9', 'a', 'Z', '-', '.', ',', ' ', '_', '+', '@', '/', ':', '٣', '０', 'é', '\n', '😀'];
function mutate(s) {
  if (!isStr(s)) return s;
  const r = rand();
  const i = Math.floor(rand() * (s.length + 1));
  if (r < 0.18) return s.slice(0, i) + pick(swaps) + s.slice(i);
  if (r < 0.34) return s.slice(0, i) + s.slice(i + 1);
  if (r < 0.48) return s.slice(0, i) + pick(swaps) + s.slice(i + 1);
  if (r < 0.56) return s.toUpperCase();
  if (r < 0.64) return s.toLowerCase();
  if (r < 0.70) return ` ${s}`;
  if (r < 0.76) return `${s}\n`;
  if (r < 0.82) return s + s;
  if (r < 0.88) return s.replace(/[0-9]/g, (d) => String.fromCharCode(0xff10 + Number(d)));
  if (r < 0.94) return s.slice(0, Math.max(0, s.length - 1));
  return s.split('').reverse().join('');
}

const out = [];
const seen = new Set();
function encode(x) {
  if (typeof x === 'string') {
    return x.isWellFormed() ? x : { $utf16: Array.from({ length: x.length }, (_, i) => x.charCodeAt(i)) };
  }
  if (Array.isArray(x)) return x.map(encode);
  if (x && typeof x === 'object') return Object.fromEntries(Object.entries(x).map(([k, y]) => [k, encode(y)]));
  return x;
}
function add(fn, args) {
  while (args.length && args[args.length - 1] === undefined) args.pop();
  const line = JSON.stringify({ fn, args: encode(args) });
  if (seen.has(line)) return;
  seen.add(line);
  out.push(line);
}

const fns = Object.keys(await import(path.resolve(root, 'build/adapter.mjs')));
const tuplesOf = (fn) => {
  const t = new Map();
  for (const a of byFn.get(fn) || []) t.set(JSON.stringify(a.slice(1)), a.slice(1));
  return [...t.values()];
};

// 1. Every validator on strings from the whole suite and on special strings, per argument tuple.
for (const fn of fns) {
  if (fn === 'locales') continue;
  const own = (byFn.get(fn) || []).map((a) => a[0]).filter(isStr);
  const tuples = sample(tuplesOf(fn), 25);
  if (!tuples.some((t) => t.length === 0)) tuples.unshift([]);
  for (const t of tuples) {
    const strs = [...sample(pool, 50), ...sample(special, 25), ...sample(own, 20).map(mutate), ...sample(own, 10)];
    for (const s of strs) add(fn, [s, ...structuredClone(t)]);
  }
}

// 2. Every locale of the locale-taking validators.
const keysOf = (file, name) => {
  const m = src(file).match(new RegExp(`const ${name} = \\{([\\s\\S]*?)\\n\\};`));
  return [...m[1].matchAll(/^ {2}'?([A-Za-z]{2}(?:[-_][A-Za-z]{2,4})?)'?:/gm)].map((x) => x[1]);
};
const localeFns = {
  isMobilePhone: v.isMobilePhoneLocales,
  isPostalCode: v.isPostalCodeLocales,
  isAlpha: v.isAlphaLocales,
  isAlphanumeric: v.isAlphanumericLocales,
  isPassportNumber: v.passportNumberLocales,
  isIdentityCard: keysOf('isIdentityCard.js', 'validators'),
  isLicensePlate: keysOf('isLicensePlate.js', 'validators'),
  isTaxID: keysOf('isTaxID.js', 'taxIdFormat'),
  isVAT: Object.keys(require('./lib/isVAT.js').vatMatchers || {}),
};
const allLocaleNames = [...new Set(Object.values(localeFns).flat())];
for (const [fn, locs] of Object.entries(localeFns)) {
  const own = [...new Set((byFn.get(fn) || []).map((a) => a[0]).filter(isStr))];
  for (const loc of [...locs, 'any', 'xx-XX', '', ...sample(allLocaleNames, 3)]) {
    for (const s of [...sample(own, 45), ...sample(own, 25).map(mutate), ...sample(special, 8)]) {
      add(fn, [s, loc]);
    }
  }
}
for (const s of sample([...new Set((byFn.get('isMobilePhone') || []).map((a) => a[0]).filter(isStr))], 120)) {
  add('isMobilePhone', [s, sample(v.isMobilePhoneLocales, 3)]);
  add('isMobilePhone', [s, 'any', { strictMode: true }]);
  add('isMobilePhone', [mutate(s), pick(v.isMobilePhoneLocales), { strictMode: rand() < 0.5 }]);
}
for (const fn of ['isFloat', 'isDecimal']) {
  const own = [...new Set((byFn.get(fn) || []).map((a) => a[0]).filter(isStr))];
  for (const loc of [...v.isFloatLocales, 'xx']) {
    for (const s of [...sample(own, 20), ...sample(own, 10).map(mutate), '1,5', '1.5', '1٫5', '١٫٥']) {
      add(fn, [s, { locale: loc }]);
    }
  }
}
for (const loc of [...v.isAlphaLocales]) {
  for (const s of sample(pool, 6)) add('isAlpha', [s, loc, { ignore: pick([' ', '-', ' -', '\'']) }]);
}
for (const cc of v.ibanLocales) {
  const own = [...new Set((byFn.get('isIBAN') || []).map((a) => a[0]).filter(isStr))];
  for (const s of sample(own, 6)) add('isIBAN', [s, { whitelist: [cc] }]);
  add('isIBAN', [pick(own), { blacklist: [cc] }]);
}

// 3. Option combinations: keys and values seen in the tests, mixed, plus truthy non-booleans.
const weird = [true, false, 0, 1, '', 'yes', null];
for (const fn of fns) {
  const opts = tuplesOf(fn).map((t) => t[0]).filter((o) => o && typeof o === 'object' && !Array.isArray(o));
  if (!opts.length) continue;
  const vals = new Map();
  for (const o of opts) for (const [k, x] of Object.entries(o)) {
    if (!vals.has(k)) vals.set(k, []);
    vals.get(k).push(x);
  }
  const keys = [...vals.keys()];
  const own = [...new Set((byFn.get(fn) || []).map((a) => a[0]).filter(isStr))];
  for (let i = 0; i < 160; i++) {
    const o = {};
    for (const k of keys) {
      const r = rand();
      if (r < 0.45) continue;
      const seenVals = vals.get(k);
      o[k] = r < 0.9 || !seenVals.every((x) => typeof x === 'boolean') ? pick(seenVals) : pick(weird);
    }
    add(fn, [rand() < 0.75 ? pick(own) : mutate(pick(own)), o]);
  }
}

// 4. Wrong-typed first arguments and odd option containers for every validator.
for (const fn of fns) {
  if (fn === 'locales') continue;
  for (const x of [null, 1, true, [], {}, ['a'], { toString: 'x' }]) add(fn, [x]);
}
for (const n of ['isAlphaLocales', 'isAlphanumericLocales', 'passportNumberLocales', 'isFloatLocales', 'isMobilePhoneLocales', 'isPostalCodeLocales', 'ibanLocales', 'nope']) add('locales', [n]);

fs.writeFileSync(outFile, `${out.join('\n')}\n`);
console.log(`${out.length} inputs`);
