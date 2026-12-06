//! A JS regex rewritten for the `regex` crate (a DFA, far faster than a backtracking
//! interpreter). Patterns it cannot rewrite with the same meaning give `None` and stay with
//! `regress` alone.
//!
//! The rewrite holds for any input in a regex with `u`, and for input without astral characters
//! in one without `u` (there JS sees an astral character as two code units). In a regex with `i`
//! and without `u`, every character and class is expanded with JS's own case rule up front, so
//! the `regex` crate's case folding is never used.

use std::sync::LazyLock;

const DIGIT: &[(u32, u32)] = &[(0x30, 0x39)];
const WORD: &[(u32, u32)] = &[(0x30, 0x39), (0x41, 0x5A), (0x5F, 0x5F), (0x61, 0x7A)];
const SPACE: &[(u32, u32)] = &[
    (0x9, 0xD),
    (0x20, 0x20),
    (0xA0, 0xA0),
    (0x1680, 0x1680),
    (0x2000, 0x200A),
    (0x2028, 0x2029),
    (0x202F, 0x202F),
    (0x205F, 0x205F),
    (0x3000, 0x3000),
    (0xFEFF, 0xFEFF),
];

/// A rewritten regex. When not `exact` it matches a superset of what the JS regex matches
/// (backreferences become `.*`, lookarounds are dropped), so only its "no match" is final.
pub(crate) struct Fast {
    pub(crate) re: regex::bytes::Regex,
    pub(crate) exact: bool,
    unicode: bool,
}

impl Fast {
    /// Whether this rewrite answers for `s`.
    pub(crate) fn covers(&self, s: &str) -> bool {
        self.unicode || !s.bytes().any(|b| b >= 0xF0)
    }
}

pub(crate) fn compile(pattern: &str, flags: &str) -> Option<Fast> {
    let (source, exact) =
        translate(pattern, flags, false).or_else(|| translate(pattern, flags, true))?;
    let re = regex::bytes::RegexBuilder::new(&source)
        .size_limit(1 << 24)
        .build()
        .ok()?;
    Some(Fast {
        re,
        exact,
        unicode: flags.contains('u'),
    })
}

fn translate(pattern: &str, flags: &str, superset: bool) -> Option<(String, bool)> {
    if flags.chars().any(|c| !matches!(c, 'i' | 's' | 'u' | 'd')) {
        return None;
    }
    let unicode = flags.contains('u');
    let fold = flags.contains('i');
    let t = Translator {
        chars: pattern.chars().collect(),
        at: 0,
        unicode,
        fold,
        expand: fold && !unicode,
        dot_all: flags.contains('s'),
        superset,
    };
    let body = t.run()?;
    let body = if fold && unicode {
        format!("(?i){body}")
    } else {
        body
    };
    Some((body, !superset))
}

/// JS `Canonicalize` without `u`: `toUpperCase` when it gives one code unit, never mapping a
/// non-ASCII character to an ASCII one.
static CANON: LazyLock<Vec<u16>> = LazyLock::new(|| {
    (0..=0xFFFFu32)
        .map(|c| {
            let Some(ch) = char::from_u32(c) else {
                return c as u16;
            };
            let mut up = ch.to_uppercase();
            match (up.next(), up.next()) {
                (Some(u), None) if (u as u32) <= 0xFFFF && !(c >= 128 && (u as u32) < 128) => {
                    u as u16
                }
                _ => c as u16,
            }
        })
        .collect()
});

/// The characters sharing each canonical form, where more than one does.
static SAME_CANON: LazyLock<std::collections::HashMap<u16, Vec<u16>>> = LazyLock::new(|| {
    let mut groups: std::collections::HashMap<u16, Vec<u16>> = std::collections::HashMap::new();
    for (c, &t) in CANON.iter().enumerate() {
        groups.entry(t).or_default().push(c as u16);
    }
    groups.retain(|_, v| v.len() > 1);
    groups
});

struct Bits(Vec<u64>);

impl Bits {
    fn new() -> Bits {
        Bits(vec![0; 1024])
    }

    fn add(&mut self, lo: u32, hi: u32) {
        for c in lo..=hi.min(0xFFFF) {
            self.0[(c >> 6) as usize] |= 1 << (c & 63);
        }
    }

    fn has(&self, c: u32) -> bool {
        (self.0[(c >> 6) as usize] >> (c & 63)) & 1 == 1
    }

    fn closure(&self) -> Bits {
        let canon = &*CANON;
        let mut out = Bits(self.0.clone());
        for (i, &word) in self.0.iter().enumerate() {
            let mut w = word;
            while w != 0 {
                let c = i * 64 + w.trailing_zeros() as usize;
                w &= w - 1;
                let t = canon[c];
                out.add(u32::from(t), u32::from(t));
                if let Some(same) = SAME_CANON.get(&t) {
                    for &x in same {
                        out.add(u32::from(x), u32::from(x));
                    }
                }
            }
        }
        out
    }

    fn ranges(&self) -> String {
        let usable = |c: u32| self.has(c) && !(0xD800..0xE000).contains(&c);
        let mut out = String::new();
        let mut c = 0;
        while c <= 0xFFFF {
            if !usable(c) {
                c += 1;
                continue;
            }
            let lo = c;
            while c < 0xFFFF && usable(c + 1) {
                c += 1;
            }
            out.push_str(&format!(r"\x{{{lo:X}}}-\x{{{c:X}}}"));
            c += 1;
        }
        out
    }
}

enum Atom {
    Char(u32),
    Set(char),
}

impl Atom {
    fn item(self) -> Item {
        match self {
            Atom::Char(u) => Item::Range(u, u),
            Atom::Set(l) => Item::Set(l),
        }
    }
}

enum Item {
    Range(u32, u32),
    Set(char),
}

fn set_ranges(letter: char) -> (&'static [(u32, u32)], bool) {
    match letter {
        'd' => (DIGIT, false),
        'D' => (DIGIT, true),
        'w' => (WORD, false),
        'W' => (WORD, true),
        's' => (SPACE, false),
        _ => (SPACE, true),
    }
}

fn range_text(ranges: &[(u32, u32)]) -> String {
    ranges
        .iter()
        .map(|(lo, hi)| format!(r"\x{{{lo:X}}}-\x{{{hi:X}}}"))
        .collect()
}

struct Translator {
    chars: Vec<char>,
    at: usize,
    unicode: bool,
    fold: bool,
    expand: bool,
    dot_all: bool,
    superset: bool,
}

impl Translator {
    fn peek(&self, k: usize) -> Option<char> {
        self.chars.get(self.at + k).copied()
    }

    fn run(mut self) -> Option<String> {
        let mut out = String::with_capacity(self.chars.len() * 2);
        while let Some(c) = self.peek(0) {
            self.at += 1;
            match c {
                '\\' => out.push_str(&self.escape_outside()?),
                '.' => out.push_str(if self.dot_all {
                    "(?s:.)"
                } else {
                    r"[^\x{A}\x{D}\x{2028}\x{2029}]"
                }),
                '(' => {
                    if self.peek(0) == Some('?') {
                        match (self.peek(1), self.peek(2)) {
                            (Some(':'), _) => self.at += 2,
                            (Some('<'), Some(n)) if n != '=' && n != '!' => {
                                let close = self.chars[self.at..].iter().position(|&c| c == '>')?;
                                self.at += close + 1;
                            }
                            (Some('=' | '!'), _) | (Some('<'), Some('=' | '!'))
                                if self.superset =>
                            {
                                self.skip_group()?;
                                continue;
                            }
                            _ => return None,
                        }
                    }
                    out.push_str("(?:");
                }
                ')' | '|' | '*' | '+' | '?' | '^' | '$' => out.push(c),
                '{' => match self.quantifier() {
                    Some(q) => out.push_str(&q),
                    None if self.unicode => return None,
                    None => out.push_str(&self.class_text(false, vec![Item::Range(0x7B, 0x7B)])?),
                },
                '[' => out.push_str(&self.class()?),
                _ => out.push_str(&self.class_text(false, vec![Item::Range(c as u32, c as u32)])?),
            }
        }
        Some(out)
    }

    fn skip_group(&mut self) -> Option<()> {
        let mut depth = 1;
        let mut in_class = false;
        while depth > 0 {
            let c = self.peek(0)?;
            self.at += 1;
            match c {
                '\\' => self.at += 1,
                '[' => in_class = true,
                ']' => in_class = false,
                '(' if !in_class => depth += 1,
                ')' if !in_class => depth -= 1,
                _ => {}
            }
        }
        Some(())
    }

    fn quantifier(&mut self) -> Option<String> {
        let rest: String = self.chars[self.at..].iter().take(40).collect();
        let end = rest.find('}')?;
        let inner = &rest[..end];
        let (lo, hi) = match inner.split_once(',') {
            Some((lo, hi)) => (lo, Some(hi)),
            None => (inner, None),
        };
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(lo) || hi.is_some_and(|h| !h.is_empty() && !digits(h)) {
            return None;
        }
        self.at += inner.chars().count() + 1;
        Some(format!("{{{inner}}}"))
    }

    fn escape_outside(&mut self) -> Option<String> {
        let c = self.peek(0)?;
        match c {
            'b' | 'B' => {
                if self.fold && self.unicode {
                    return None;
                }
                self.at += 1;
                Some(format!(r"(?-u:\{c})"))
            }
            '1'..='9' | 'k' if self.superset => {
                self.at += 1;
                if c == 'k' && self.peek(0) == Some('<') {
                    let close = self.chars[self.at..].iter().position(|&c| c == '>')?;
                    self.at += close + 1;
                }
                while c != 'k' && self.peek(0).is_some_and(|d| d.is_ascii_digit()) {
                    self.at += 1;
                }
                Some("(?s:.)*".into())
            }
            _ => {
                let item = self.escape_atom(false)?.item();
                self.class_text(false, vec![item])
            }
        }
    }

    fn escape_atom(&mut self, in_class: bool) -> Option<Atom> {
        let c = self.peek(0)?;
        self.at += 1;
        let hex = |t: &mut Self, n: usize| -> Option<u32> {
            let digits: String = t.chars.get(t.at..t.at + n)?.iter().collect();
            if digits.chars().all(|d| d.is_ascii_hexdigit()) {
                t.at += n;
                u32::from_str_radix(&digits, 16).ok()
            } else {
                None
            }
        };
        Some(match c {
            'd' | 'D' | 'w' | 'W' | 's' | 'S' => Atom::Set(c),
            't' => Atom::Char(0x9),
            'n' => Atom::Char(0xA),
            'v' => Atom::Char(0xB),
            'f' => Atom::Char(0xC),
            'r' => Atom::Char(0xD),
            'b' if in_class => Atom::Char(0x8),
            '0' if !self.peek(0).is_some_and(|d| d.is_ascii_digit()) => Atom::Char(0),
            'c' => {
                let l = self.peek(0).filter(char::is_ascii_alphabetic)?;
                self.at += 1;
                Atom::Char(l as u32 % 32)
            }
            'x' => Atom::Char(hex(self, 2)?),
            'u' => {
                if self.unicode && self.peek(0) == Some('{') {
                    let close = self.chars[self.at..].iter().position(|&c| c == '}')?;
                    let digits: String = self.chars[self.at + 1..self.at + close].iter().collect();
                    self.at += close + 1;
                    Atom::Char(u32::from_str_radix(&digits, 16).ok()?)
                } else {
                    Atom::Char(hex(self, 4)?)
                }
            }
            _ if c.is_ascii_alphanumeric() => return None,
            _ => Atom::Char(c as u32),
        })
    }

    fn class_atom(&mut self) -> Option<Atom> {
        let c = self.peek(0)?;
        self.at += 1;
        if c == '\\' {
            self.escape_atom(true)
        } else {
            Some(Atom::Char(c as u32))
        }
    }

    fn class(&mut self) -> Option<String> {
        let negated = self.peek(0) == Some('^');
        if negated {
            self.at += 1;
        }
        if self.peek(0) == Some(']') {
            self.at += 1;
            return if negated { Some("(?s:.)".into()) } else { None };
        }
        let mut items = Vec::new();
        while self.peek(0)? != ']' {
            let lo = self.class_atom()?;
            if self.peek(0) == Some('-') && self.peek(1).is_some_and(|c| c != ']') {
                self.at += 1;
                let hi = self.class_atom()?;
                match (lo, hi) {
                    (Atom::Char(lo), Atom::Char(hi)) => items.push(Item::Range(lo, hi)),
                    _ if self.unicode => return None,
                    (lo, hi) => {
                        items.push(lo.item());
                        items.push(Item::Range(0x2D, 0x2D));
                        items.push(hi.item());
                    }
                }
            } else {
                items.push(lo.item());
            }
        }
        self.at += 1;
        self.class_text(negated, items)
    }

    fn class_text(&self, negated: bool, items: Vec<Item>) -> Option<String> {
        let neg = if negated { "^" } else { "" };
        if self.expand {
            let mut bits = Bits::new();
            for item in items {
                match item {
                    Item::Range(lo, hi) => {
                        if hi > 0xFFFF {
                            return None;
                        }
                        bits.add(lo, hi);
                    }
                    Item::Set(l) => {
                        let (ranges, complement) = set_ranges(l);
                        let mut set = Bits::new();
                        for &(lo, hi) in ranges {
                            set.add(lo, hi);
                        }
                        for (w, s) in bits.0.iter_mut().zip(&set.0) {
                            *w |= if complement { !s } else { *s };
                        }
                    }
                }
            }
            let body = bits.closure().ranges();
            if body.is_empty() {
                return if negated { Some("(?s:.)".into()) } else { None };
            }
            return Some(format!("[{neg}{body}]"));
        }
        let mut body = String::new();
        for item in items {
            match item {
                Item::Range(lo, hi) => {
                    if !self.unicode && hi > 0xFFFF {
                        return None;
                    }
                    let pieces: Vec<(u32, u32)> = [(lo, hi.min(0xD7FF)), (lo.max(0xE000), hi)]
                        .into_iter()
                        .filter(|(l, h)| l <= h)
                        .collect();
                    if pieces.is_empty() {
                        return None;
                    }
                    body.push_str(&range_text(&pieces));
                }
                Item::Set(l) => {
                    if self.fold && self.unicode && matches!(l, 'w' | 'W') {
                        return None;
                    }
                    let (ranges, complement) = set_ranges(l);
                    let inner = if complement { "^" } else { "" };
                    body.push_str(&format!("[{inner}{}]", range_text(ranges)));
                }
            }
        }
        Some(format!("[{neg}{body}]"))
    }
}
