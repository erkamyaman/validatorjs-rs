# validatorjs-rs

[validator.js](https://github.com/validatorjs/validator.js) for Rust: all of its validators and
sanitizers, with the same answers as validator.js 13.15.35 on 128,175 of 128,200 calls recorded
from it, and the other 25 explained below.

validator.js is the string validation library of the JavaScript world (38.2 million npm downloads
a week, 23.7k GitHub stars, measured 2026-12-06). Rust's [`validator`](https://crates.io/crates/validator)
crate covers about a dozen checks (email, URL, IP, length, range, card, regex and a few more);
phone numbers, postal codes, IBANs and tax IDs each live in separate crates with their own rules.
This crate gives you validator.js's 100-odd checks in one place, with its locale tables
(mobile phones in 160+ locales, postal codes, tax IDs, VAT numbers, passports, identity cards,
license plates) and its exact rules, so a Rust backend accepts the same input as the JavaScript
form in front of it.

```toml
[dependencies]
validatorjs-rs = { git = "https://github.com/erkamyaman/validatorjs-rs" }
```

```rust
use validatorjs_rs::{
    is_email, is_iban, is_mobile_phone, normalize_email, EmailOptions, Error, IbanOptions,
    MobilePhoneOptions, NormalizeEmailOptions,
};

assert!(is_email("foo@bar.com", &EmailOptions::default()));
let with_name = EmailOptions { allow_display_name: true, ..Default::default() };
assert!(is_email("Foo Bar <foo@bar.com>", &with_name));

assert_eq!(is_mobile_phone("+905551234567", "tr-TR", &MobilePhoneOptions::default()), Ok(true));
assert_eq!(
    is_mobile_phone("+905551234567", "xx-XX", &MobilePhoneOptions::default()),
    Err(Error::InvalidLocale("xx-XX".into())),
);

assert!(is_iban("GB82WEST12345698765432", &IbanOptions::default()));
assert_eq!(
    normalize_email("Foo.Bar@Gmail.com", &NormalizeEmailOptions::default()).as_deref(),
    Some("foobar@gmail.com"),
);
```

> [!IMPORTANT]
> **No crypto token.** This project has no coin or token, and never will. Any token using its name or mine (for example on pump.fun) is not mine: I did not create it, I don't endorse it, and I take no money from it. Don't buy it.

## The API

- One function per validator.js export, in snake case: `isEmail` is `is_email`, `normalizeEmail`
  is `normalize_email`, `toDate` is `to_date`. Each takes `&str`.
- Options are typed structs (`EmailOptions`, `UrlOptions`, `StrongPasswordOptions`, ...) whose
  `Default` is validator.js's default. Fields are snake case (`allow_display_name`).
- A function returns `Result<_, Error>` only where validator.js itself throws (an unknown locale,
  country code or card provider), and `Display` on the error gives validator.js's message.
- Locale lists validator.js exports are constants in its order (`MOBILE_PHONE_LOCALES`,
  `POSTAL_CODE_LOCALES`, ...).
- No `unsafe`, two dependencies. [`regress`](https://crates.io/crates/regress) is an ECMAScript
  regex engine, so validator.js's regexes run as written, over UTF-16 code units like V8 runs
  them. [`regex`](https://crates.io/crates/regex) runs a rewritten copy of each regex as a DFA
  wherever the rewrite means exactly the same (see [Speed](#speed)).

For the full reference, run `cargo doc --open`.

## How it is checked

The port is checked against validator.js itself, not against a reading of its source. Every call
below was run in validator.js 13.15.35 (commit `7a80797`), and the result or the error it threw
was recorded:

| Source | Calls |
| --- | ---: |
| validator.js's own test suite, run through a recording adapter (`record --from-tests`) | 9,792 |
| generated inputs: every export, valid and invalid values, every option and locale, wrong-typed and missing arguments, non-ASCII, emoji, lone surrogates | 118,408 |
| **total** | **128,200** |

Results are compared exactly: return values, the error class and message of every throw
(`TypeError: Expected a string but received a null`, `Invalid locale 'xx-XX'`), with the clock
pinned (`isAfter`, `isDate`, `isIdentityCard` read the current time) and `TZ=UTC`.

| Check | Result |
| --- | --- |
| recorded calls | 128,175 / 128,200 match exactly; 25 are the lone-surrogate cases below |
| fuzzing (`rust-anything fuzz`, 12 seeds) | 191,998 new calls, 0 differences |
| `rust-anything gate` | passes: fmt, clippy, tests, behavior, and about 5,500 held-out inputs the recording does not contain (a new random set each run) |

Run the replay yourself, no Node needed:

```sh
cargo test -p validatorjs-verify --test recorded -- --nocapture
```

It prints `128175/128200 cases match, 25 known differences, 0 mismatches`. Re-running the
comparison against validator.js itself (clones 13.15.35, builds it, and runs the recorded calls
through both) needs Node 20+ and [Rust Anything](https://github.com/erkamyaman/rust-anything)
5.1.1:

```sh
npm i -g rust-anything@5.1.1
scripts/verify.sh
```

CI runs both on every push. `scripts/record.sh` records the cases again from scratch.

The `bridge` folder only asks this crate from Node for these checks. Its clock stands still on
14 November 2023, so don't use it in an app.

## Speed

On the same inputs, validatorjs-rs is faster than validator.js on 17 of 21 commonly used
validators, 1.93x faster by geometric mean. Nanoseconds per call, lower is better:

| Function | Inputs | validator.js | validatorjs-rs | Speedup |
|---|---:|---:|---:|---:|
| `isJSON` | 104 | 2267 | 6.3 | 362x |
| `isEmail` | 163 | 851 | 156 | 5.5x |
| `isFQDN` | 133 | 191 | 50 | 3.8x |
| `isIP` | 164 | 132 | 44 | 3.0x |
| `normalizeEmail` | 128 | 400 | 159 | 2.5x |
| `escape` | 85 | 240 | 105 | 2.3x |
| `isDate` | 126 | 272 | 130 | 2.1x |
| `isHexColor` | 109 | 65 | 32 | 2.0x |
| `isPostalCode` | 8,504 | 60 | 33 | 1.8x |
| `isStrongPassword` | 104 | 1670 | 982 | 1.7x |
| `isTaxID` | 5,167 | 112 | 68 | 1.6x |
| `isURL` | 202 | 747 | 466 | 1.6x |
| `isIBAN` | 140 | 329 | 252 | 1.3x |
| `isAlpha` | 8,542 | 52 | 41 | 1.3x |
| `isUUID` | 116 | 37 | 33 | 1.1x |
| `isMobilePhone` | 16,662 | 79 | 73 | 1.1x |
| `isNumeric` | 109 | 90 | 88 | 1.0x |
| `isBase64` | 1,043 | 541 | 566 | 0.96x |
| `isCreditCard` | 132 | 169 | 237 | 0.71x |
| `isMACAddress` | 139 | 110 | 167 | 0.66x |
| `isISO8601` | 169 | 65 | 251 | 0.26x |

- **Inputs:** every recorded single-string call of these functions (default options), plus the
  recorded `(string, locale)` calls of the four locale validators. Both sides first check every
  answer against the recorded one.
- **Timing:** at least 200,000 calls per round, 2 warm-up rounds, then the median of 9 rounds.
  Each side runs 3 times, interleaved, and the best median is kept.
- **Setup:** Apple M4, macOS. validator.js 13.15.35 (the esbuild bundle `scripts/setup-original.sh`
  makes) on Node 24.15.0. validatorjs-rs built in release mode with rustc 1.100.0. Measured
  2026-12-06.
- **Re-run:** `bench/run.sh`.

**Why it is fast.** V8 compiles regexes to machine code, and `regress` is an interpreter, so
running validator.js's regexes through `regress` alone was about 3x slower than validator.js.
Instead, each regex is rewritten for the [`regex`](https://crates.io/crates/regex) crate's DFA
wherever the rewrite means exactly the same thing:
- **Case-insensitive regexes without `u`:** every class is expanded ahead of time with JS's own
  case rule (`toUpperCase`, never mapping a non-ASCII character to an ASCII one).
- **Astral input:** input with astral characters goes to `regress` when the regex has no `u`.
- **Backreferences and lookarounds:** the DFA only rules out non-matches, and `regress` decides
  the rest.

In debug builds every DFA answer is checked against `regress`, so the 128,200 recorded cases
check both engines.

**The four that are not faster:**
- `isISO8601` and `isMACAddress` use lookaheads and backreferences, so their valid inputs still
  go through `regress`.
- `isCreditCard` makes up to nine small regex calls per call.
- `isBase64` is on par (0.96x).

## Where it differs

- **Lone surrogates.** A JavaScript string can hold half of a surrogate pair; a Rust `&str`
  cannot. The 25 recorded calls with such strings (`trim`, `ltrim`, `rtrim`, `blacklist`,
  `stripLow`, `normalizeEmail`, and `isEmail`, where validator.js throws `URIError`) are listed in
  [`cases/known-diffs.jsonl`](https://github.com/erkamyaman/validatorjs-rs/blob/main/cases/known-diffs.jsonl).
- **Time zone.** Dates without a zone (`isDate`, `toDate`, `isAfter`) are read as UTC, and "today"
  is today in UTC. validator.js uses the process's local zone, so it agrees with this crate when
  run with `TZ=UTC`.
- **Arguments are typed.** validator.js accepts anything and has answers for it (`isLength(str, 3,
  "8")`, a `RegExp` or a number where a string is expected). Here the types rule those out. The
  recording holds such calls too, and they match: `verify/` reads JavaScript arguments the way
  validator.js does and maps them onto the typed API.
- **Invalid patterns.** Some arguments end up inside a regex. Where one makes that regex invalid
  (`trim("x", "z-a")`), validator.js throws a `SyntaxError`. Here `trim`, `ltrim` and `rtrim`
  return the text unchanged, `is_email` skips `blacklisted_chars`, and `is_decimal`
  (`decimal_digits`) and `is_currency` (`decimal_separator`, `thousands_separator`) return `false`.
  `blacklist`, `whitelist` and `matches` report it.
- **Accidental errors.** `isPassportNumber` with `"us"` in small letters and `isDate` with a format
  that mixes two separators throw a `TypeError` in validator.js. Here they return `false`.
- **Rare patterns in `matches`.** Your pattern runs in `regress`, not in V8. The two read a few rare
  patterns differently: `\u{61}` without the `u` flag, a quantifier after `\b`, some classes with the
  `v` flag, and `ſ`, `ı` or the Kelvin sign in a pattern with the `i` flag.
- **New letters.** Upper and lower case follow the Unicode version of your Rust compiler, so a letter
  that got its partner only recently, such as `ɷ` (U+0277), can answer differently than in Node.
- **Large numbers in another base.** `to_int` with a radix other than 10 can differ in the last
  digits above 2^53.

## What the port had to match

Behaviors of validator.js that a straightforward port gets wrong. This one gives the same answers:

- Regexes with `/i` and no `u` flag fold case by simple ASCII-compatible rules: `ſ` (long s), `K`
  (Kelvin sign) and `ı` must not match `s`, `k` and `i`. `regress` folds them, so the port maps
  them out first.
- `isByteLength` counts UTF-8 bytes; `isLength` counts UTF-16 units, minus surrogate pairs and
  variation selectors.
- `isStrongPassword` counts length in UTF-16 units but unique characters by code point.
- `isInt` compares `min`/`max` given as strings lexicographically, as JS compares two strings.
- `isFloat` with a locale it does not know puts `\undefined` into its regex, where `\u` is a
  plain `u`: `isFloat("1undefined5", { locale: "xx" })` is `true`.
- `isAlpha` and `isAlphanumeric` escape the letter `s` in their `ignore` string into `\s`, so
  `isAlpha("a b", "en-US", { ignore: "s" })` is `true`.
- `isFQDN`'s `allow_wildcard` must be exactly `true`; any other truthy value is ignored.
- `isPassportNumber` uppercases the country code to check it exists but looks the pattern up as
  given, so `"us"` passes the check and then throws a `TypeError`.
- `isVAT` for `AU` computes a checksum that is `NaN` for some inputs, which compares false.
- `toDate` is V8's own date parser, ported: a bare number is a year (`50` is 1950), only 9
  significant fraction digits are kept, and out-of-range zone offsets wrap like V8's small ints.
- `isAfter`'s default comparison date comes from `Date().toString()`, which drops milliseconds.
- `isDate` and `isISO8601` strict mode reject `2023-02-30` by building a `Date` and checking
  that the day did not roll over into March; the port reproduces the rollover.
- `isJSON` accepts exactly what `JSON.parse` accepts (and checks the result is an object).
- `isIBAN` computes the mod-97 checksum 7 digits at a time.
- `isISO6346`'s `^` and `$` bind to separate alternatives of its regex.
- `isTaxID`'s checksum for `uk-UA` can go negative.
- `isCreditCard`'s Mastercard regex has no grouping around its alternatives.
- `isISBN` reads its version as `String(options?.version || options)`.
- Options set to `null` throw a `TypeError` only where validator.js reads them, so
  `isIPRange("x", null)` is `false` but `isIPRange("1.2.3.4/8", null)` throws.

## Versions

`0.1.x` matches validator.js 13.15.35. A new validator.js release means recording again
(`scripts/record.sh`), porting what changed until every case matches, and a new minor version
here. Bug fixes that bring an answer closer to validator.js are patch releases.

## License

MIT, like validator.js. This crate is a port of validator.js, Copyright (c) 2018 Chris O'Hara;
see [LICENSE](https://github.com/erkamyaman/validatorjs-rs/blob/main/LICENSE). Its regexes, locale tables and error messages come from validator.js.

Ported and verified with [Rust Anything](https://github.com/erkamyaman/rust-anything).
