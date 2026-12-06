//! The JavaScript semantics validator.js relies on: its regexes (run by `regress`, an
//! ECMAScript engine, over UTF-16 code units as V8 runs them), whitespace, string length in
//! UTF-16 units, and number parsing and printing.

/// A JS regex literal, compiled once.
pub(crate) struct Re {
    re: regress::Regex,
    unicode: bool,
    hidden: Vec<u16>,
    fast: Option<crate::fast_re::Fast>,
}

/// `re!("pattern")` or `re!("pattern", "flags")`: a `&'static Re` for a JS regex literal.
macro_rules! re {
    ($pattern:expr) => {
        $crate::js::re!($pattern, "")
    };
    ($pattern:expr, $flags:expr) => {{
        static RE: std::sync::LazyLock<$crate::js::Re> =
            std::sync::LazyLock::new(|| $crate::js::Re::new($pattern, $flags));
        &*RE
    }};
}
pub(crate) use re;

/// One match: the UTF-16 range of the whole match and of each capture group.
pub(crate) struct Found {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) groups: Vec<Option<(usize, usize)>>,
}

impl Re {
    /// Compiles `pattern` with JS `flags`. The `g` and `y` flags only matter to callers (the
    /// helpers below take them as arguments), so they are dropped here.
    pub(crate) fn new(pattern: &str, flags: &str) -> Re {
        let flags: String = flags.chars().filter(|c| !matches!(c, 'g' | 'y')).collect();
        let unicode = flags.contains('u') || flags.contains('v');
        let re = regress::Regex::with_flags(&ucs2_pattern(pattern, unicode), flags.as_str())
            .unwrap_or_else(|e| panic!("bad regex /{pattern}/{flags}: {e}"));
        let hidden = hidden_folds(pattern, &flags, unicode);
        let fast = crate::fast_re::compile(pattern, &flags);
        Re {
            re,
            unicode,
            hidden,
            fast,
        }
    }

    /// Builds a regex at run time, as `new RegExp(pattern, flags)`; `None` where JS throws.
    pub(crate) fn dynamic(pattern: &str, flags: &str) -> Option<std::rc::Rc<Re>> {
        type Cache = std::collections::HashMap<(String, String), Option<std::rc::Rc<Re>>>;
        thread_local! {
            static CACHE: std::cell::RefCell<Cache> = std::cell::RefCell::default();
        }
        let key = (pattern.to_string(), flags.to_string());
        if let Some(hit) = CACHE.with_borrow(|c| c.get(&key).cloned()) {
            return hit;
        }
        let unicode = flags.contains('u') || flags.contains('v');
        let clean: String = flags.chars().filter(|c| !matches!(c, 'g' | 'y')).collect();
        let built = regress::Regex::with_flags(&ucs2_pattern(pattern, unicode), clean.as_str())
            .ok()
            .map(|re| {
                std::rc::Rc::new(Re {
                    re,
                    unicode,
                    hidden: hidden_folds(pattern, &clean, unicode),
                    fast: crate::fast_re::compile(pattern, &clean),
                })
            });
        CACHE.with_borrow_mut(|c| {
            if c.len() >= 256 {
                c.clear();
            }
            c.insert(key, built.clone());
        });
        built
    }

    /// `re.test(s)`.
    pub(crate) fn test(&self, s: &str) -> bool {
        self.fast_answer(s).unwrap_or_else(|| self.slow_test(s))
    }

    fn slow_test(&self, s: &str) -> bool {
        if s.is_ascii() {
            return self.re.find_from_ascii(s, 0).next().is_some();
        }
        let units: Vec<u16> = s.encode_utf16().collect();
        self.find_at(&units, 0).is_some()
    }

    /// `re.test(s)` from the DFA rewrite, where it settles the answer.
    fn fast_answer(&self, s: &str) -> Option<bool> {
        let fast = self.fast.as_ref().filter(|f| f.covers(s))?;
        let found = fast.re.is_match(s.as_bytes());
        if found && !fast.exact {
            return None;
        }
        debug_assert_eq!(found, self.slow_test(s), "{} on {s:?}", fast.re);
        Some(found)
    }

    fn find_ascii(&self, s: &str, start: usize) -> Option<Found> {
        if start > s.len() {
            return None;
        }
        let m = self.re.find_from_ascii(s, start).next()?;
        Some(Found {
            start: m.range.start,
            end: m.range.end,
            groups: m
                .captures
                .iter()
                .map(|g| g.as_ref().map(|r| (r.start, r.end)))
                .collect(),
        })
    }

    /// The first match at or after UTF-16 index `start`.
    pub(crate) fn find_at(&self, units: &[u16], start: usize) -> Option<Found> {
        if start > units.len() {
            return None;
        }
        let m = if self.unicode {
            self.re.find_from_utf16(units, start).next()
        } else if units.iter().any(|u| self.hidden.contains(u)) {
            let masked: Vec<u16> = units
                .iter()
                .map(|u| {
                    if self.hidden.contains(u) {
                        HIDDEN_AS
                    } else {
                        *u
                    }
                })
                .collect();
            self.re.find_from_ucs2(&masked, start).next()
        } else {
            self.re.find_from_ucs2(units, start).next()
        }?;
        Some(Found {
            start: m.range.start,
            end: m.range.end,
            groups: m
                .captures
                .iter()
                .map(|g| g.as_ref().map(|r| (r.start, r.end)))
                .collect(),
        })
    }

    /// `s.match(re)` for a regex without `g`: the whole match and the groups, `None` for a group
    /// that did not take part.
    pub(crate) fn exec(&self, s: &str) -> Option<Vec<Option<String>>> {
        if self.fast_answer(s) == Some(false) {
            return None;
        }
        if s.is_ascii() {
            let f = self.find_ascii(s, 0)?;
            let mut out = vec![Some(s[f.start..f.end].to_string())];
            out.extend(f.groups.iter().map(|g| g.map(|(a, b)| s[a..b].to_string())));
            return Some(out);
        }
        let units: Vec<u16> = s.encode_utf16().collect();
        let f = self.find_at(&units, 0)?;
        let mut out = vec![Some(lossy(&units[f.start..f.end]))];
        out.extend(f.groups.iter().map(|g| g.map(|(a, b)| lossy(&units[a..b]))));
        Some(out)
    }

    /// `s.replace(re, f)`: every match when `global`, else the first. `f` gets the whole match
    /// and the groups as `exec` gives them.
    pub(crate) fn replace_with(
        &self,
        s: &str,
        global: bool,
        mut f: impl FnMut(&[Option<String>]) -> String,
    ) -> String {
        if self.fast_answer(s) == Some(false) {
            return s.to_string();
        }
        if s.is_ascii() {
            let mut out = String::with_capacity(s.len());
            let (mut last, mut at) = (0, 0);
            while let Some(m) = self.find_ascii(s, at) {
                out.push_str(&s[last..m.start]);
                let mut parts = vec![Some(s[m.start..m.end].to_string())];
                parts.extend(m.groups.iter().map(|g| g.map(|(a, b)| s[a..b].to_string())));
                out.push_str(&f(&parts));
                last = m.end;
                if !global {
                    break;
                }
                at = if m.end == m.start { m.end + 1 } else { m.end };
                if at > s.len() {
                    break;
                }
            }
            out.push_str(&s[last.min(s.len())..]);
            return out;
        }
        let units: Vec<u16> = s.encode_utf16().collect();
        let mut out: Vec<u16> = Vec::with_capacity(units.len());
        let mut last = 0;
        let mut at = 0;
        while let Some(m) = self.find_at(&units, at) {
            out.extend_from_slice(&units[last..m.start]);
            let mut parts = vec![Some(lossy(&units[m.start..m.end]))];
            parts.extend(m.groups.iter().map(|g| g.map(|(a, b)| lossy(&units[a..b]))));
            out.extend(f(&parts).encode_utf16());
            last = m.end;
            if !global {
                break;
            }
            at = if m.end == m.start {
                advance(&units, m.end, self.unicode)
            } else {
                m.end
            };
            if at > units.len() {
                break;
            }
        }
        out.extend_from_slice(&units[last.min(units.len())..]);
        lossy(&out)
    }

    /// `s.replace(re, replacement)` with a plain replacement (no `$` patterns in it).
    pub(crate) fn replace(&self, s: &str, global: bool, replacement: &str) -> String {
        if let Some(out) = self.fast_replace(s, global, replacement) {
            debug_assert_eq!(
                out,
                self.replace_with(s, global, |_| replacement.to_string())
            );
            return out;
        }
        self.replace_with(s, global, |_| replacement.to_string())
    }

    /// `replace` from the DFA rewrite, where every match is non-empty (JS and the `regex` crate
    /// step past an empty match differently).
    fn fast_replace(&self, s: &str, global: bool, replacement: &str) -> Option<String> {
        let fast = self.fast.as_ref().filter(|f| f.exact && f.covers(s))?;
        let mut out = String::with_capacity(s.len());
        let mut last = 0;
        for m in fast.re.find_iter(s.as_bytes()) {
            if m.is_empty() {
                return None;
            }
            out.push_str(&s[last..m.start()]);
            out.push_str(replacement);
            last = m.end();
            if !global {
                break;
            }
        }
        out.push_str(&s[last..]);
        Some(out)
    }
}

fn advance(units: &[u16], i: usize, unicode: bool) -> usize {
    if unicode
        && i + 1 < units.len()
        && (0xD800..0xDC00).contains(&units[i])
        && (0xDC00..0xE000).contains(&units[i + 1])
    {
        i + 2
    } else {
        i + 1
    }
}

/// Without `u`, JS's `/i` compares `toUpperCase` results and never maps a non-ASCII character to
/// an ASCII one, so `ſ`, `K` (Kelvin), `Å` (Angstrom), `Ω` (Ohm), `ẞ`, `ϴ`, U+1FD3 and U+1FE3 only
/// match themselves. `regress` folds them into `s`, `k`, `å`, `ω`, `ß`, `θ`, `ΐ` and `ΰ` inside a
/// class even without `u`, so where the pattern does not name them they are matched as U+FFFF.
const NON_U_FOLDS: [u16; 9] = [
    0x0131, 0x017F, 0x212A, 0x212B, 0x2126, 0x1E9E, 0x03F4, 0x1FD3, 0x1FE3,
];
const HIDDEN_AS: u16 = 0xFFFF;

fn hidden_folds(pattern: &str, flags: &str, unicode: bool) -> Vec<u16> {
    if unicode || !flags.contains('i') || names(pattern, HIDDEN_AS) {
        return Vec::new();
    }
    NON_U_FOLDS
        .into_iter()
        .filter(|&c| !names(pattern, c))
        .collect()
}

/// Whether `c` appears in `pattern` as a character, a `\u`/`\x` escape, or inside a class range.
fn names(pattern: &str, c: u16) -> bool {
    let c = u32::from(c);
    let chars: Vec<char> = pattern.chars().collect();
    let hex = |at: usize, n: usize| -> Option<u32> {
        let digits: String = chars.get(at..at + n)?.iter().collect();
        u32::from_str_radix(&digits, 16).ok()
    };
    let (mut i, mut in_class, mut prev, mut range_from) = (0, false, None, None);
    while i < chars.len() {
        let (atom, width) = match chars[i] {
            '\\' => match chars.get(i + 1) {
                Some('u') => hex(i + 2, 4).map_or((Some(u32::from('u')), 2), |v| (Some(v), 6)),
                Some('x') => hex(i + 2, 2).map_or((Some(u32::from('x')), 2), |v| (Some(v), 4)),
                Some(e) if e.is_ascii_alphanumeric() => (None, 2),
                Some(&e) => (Some(u32::from(e)), 2),
                None => (None, 1),
            },
            '[' if !in_class => {
                in_class = true;
                (None, 1)
            }
            ']' if in_class => {
                in_class = false;
                (None, 1)
            }
            '-' if in_class && prev.is_some() => {
                range_from = prev;
                i += 1;
                continue;
            }
            ch => (Some(u32::from(ch)), 1),
        };
        if let Some(a) = atom {
            if a == c || range_from.is_some_and(|lo| lo <= c && c <= a) {
                return true;
            }
        }
        range_from = None;
        prev = if in_class { atom } else { None };
        i += width;
    }
    false
}

/// In a regex without `u`, JS reads an astral character in the pattern as its two surrogates.
/// `regress` reads the pattern as code points, so spell those out as `\uXXXX\uXXXX`.
fn ucs2_pattern(pattern: &str, unicode: bool) -> String {
    if unicode || pattern.chars().all(|c| (c as u32) < 0x10000) {
        return pattern.to_string();
    }
    let mut out = String::with_capacity(pattern.len() + 16);
    for c in pattern.chars() {
        if (c as u32) < 0x10000 {
            out.push(c);
        } else {
            let mut buf = [0u16; 2];
            for u in c.encode_utf16(&mut buf) {
                out.push_str(&format!("\\u{u:04X}"));
            }
        }
    }
    out
}

/// UTF-16 code units back to a string, lone surrogates as U+FFFD.
pub(crate) fn lossy(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// `s.length`: UTF-16 code units.
pub(crate) fn len16(s: &str) -> usize {
    s.encode_utf16().count()
}

/// JS `WhiteSpace` and `LineTerminator`: what `trim` removes and `\s` matches.
pub(crate) fn is_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}' | '\u{A}' | '\u{B}' | '\u{C}' | '\u{D}' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// `s.trim()`.
pub(crate) fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `Number(s)` for a string: whitespace trimmed, empty is 0, `0x`/`0o`/`0b` prefixes,
/// `Infinity`, otherwise a decimal literal or NaN.
pub(crate) fn to_number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(digits) = t.strip_prefix(prefix) {
            if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return digits.chars().fold(0.0, |acc, c| {
                acc * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0))
            });
        }
    }
    let (sign, body) = match t.as_bytes()[0] {
        b'+' => (1.0, &t[1..]),
        b'-' => (-1.0, &t[1..]),
        _ => (1.0, t),
    };
    if body == "Infinity" {
        return sign * f64::INFINITY;
    }
    if decimal_prefix(body) == body.len() && !body.is_empty() {
        return sign * body.parse::<f64>().unwrap_or(f64::NAN);
    }
    f64::NAN
}

/// The length of the longest prefix of `s` that is a `StrUnsignedDecimalLiteral` without
/// `Infinity`: digits, an optional fraction and an optional exponent.
fn decimal_prefix(s: &str) -> usize {
    let b = s.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize| {
        let start = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i - start
    };
    let int = digits(&mut i);
    let mut frac = 0;
    if i < b.len() && b[i] == b'.' {
        let mut j = i + 1;
        frac = digits(&mut j);
        if int > 0 || frac > 0 {
            i = j;
        }
    }
    if int == 0 && frac == 0 {
        return 0;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if digits(&mut j) > 0 {
            i = j;
        }
    }
    i
}

/// `parseFloat(s)`.
pub(crate) fn parse_float(s: &str) -> f64 {
    let t = s.trim_start_matches(is_space);
    let (sign, body) = match t.as_bytes().first() {
        Some(b'+') => (1.0, &t[1..]),
        Some(b'-') => (-1.0, &t[1..]),
        _ => (1.0, t),
    };
    if body.starts_with("Infinity") {
        return sign * f64::INFINITY;
    }
    let n = decimal_prefix(body);
    if n == 0 {
        return f64::NAN;
    }
    sign * body[..n].parse::<f64>().unwrap_or(f64::NAN)
}

/// `parseInt(s, radix)`, with `radix` already converted by `ToInt32` (0 when absent).
pub(crate) fn parse_int(s: &str, radix: i32) -> f64 {
    let t = s.trim_start_matches(is_space);
    let (sign, mut body) = match t.as_bytes().first() {
        Some(b'+') => (1.0, &t[1..]),
        Some(b'-') => (-1.0, &t[1..]),
        _ => (1.0, t),
    };
    let mut radix = radix;
    let mut strip = true;
    if radix != 0 {
        if !(2..=36).contains(&radix) {
            return f64::NAN;
        }
        if radix != 16 {
            strip = false;
        }
    } else {
        radix = 10;
    }
    if strip && (body.starts_with("0x") || body.starts_with("0X")) {
        body = &body[2..];
        radix = 16;
    }
    let digits: Vec<u32> = body
        .chars()
        .map_while(|c| c.to_digit(radix as u32))
        .collect();
    if digits.is_empty() {
        return f64::NAN;
    }
    let r = f64::from(radix);
    if radix == 10 {
        let text: String = body.chars().take(digits.len()).collect();
        return sign * text.parse::<f64>().unwrap_or(f64::NAN);
    }
    sign * digits.iter().fold(0.0, |acc, d| acc * r + f64::from(*d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_as_js() {
        assert_eq!(parse_float("  3.5abc"), 3.5);
        assert!(parse_float(".").is_nan());
        assert_eq!(parse_float("-.5e2x"), -50.0);
        assert_eq!(parse_int("0x1F", 0), 31.0);
        assert_eq!(parse_int("12px", 10), 12.0);
        assert!(to_number("12px").is_nan());
        assert_eq!(to_number(" 0b11 "), 3.0);
        assert_eq!(to_number(""), 0.0);
    }

    #[test]
    fn regex_runs_on_code_units() {
        assert!(!re!(r"^.$").test("😀"));
        for c in ["\u{131}", "\u{17F}", "\u{212A}"] {
            assert!(!re!(r"^[a-z]+$", "i").test(c), "{c}");
        }
        assert!(re!(r"^[a-z]+$", "i").test("I"));
        assert!(re!(r"^.$", "u").test("😀"));
        assert!(re!(r"^\d+$").test("123"));
        assert!(!re!(r"^\d+$").test("١٢٣"));
        assert_eq!(
            re!(r"\s+", "g").replace("a  b\u{3000}c", true, "-"),
            "a-b-c"
        );
    }
}
