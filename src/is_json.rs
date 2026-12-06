//! Port of validator.js `src/lib/isJSON.js`.

/// Options for [`is_json`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JsonOptions {
    /// Also accept `null`, `true` and `false`. Default `false`.
    pub allow_primitives: bool,
    /// Accept any JSON value, numbers and strings included. Default `false`.
    pub allow_any_value: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Top {
    Container,
    Literal,
    Scalar,
}

struct Parser<'a> {
    b: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn literal(&mut self, word: &[u8]) -> bool {
        if self.b[self.pos..].starts_with(word) {
            self.pos += word.len();
            true
        } else {
            false
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.pos;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        self.pos - start
    }

    fn number(&mut self) -> bool {
        self.eat(b'-');
        if !self.eat(b'0') && self.digits() == 0 {
            return false;
        }
        if self.eat(b'.') && self.digits() == 0 {
            return false;
        }
        if self.eat(b'e') || self.eat(b'E') {
            if !self.eat(b'+') {
                self.eat(b'-');
            }
            if self.digits() == 0 {
                return false;
            }
        }
        true
    }

    /// A string after its opening quote. Lone surrogate escapes are fine, as in JS.
    fn string(&mut self) -> bool {
        loop {
            match self.peek() {
                None => return false,
                Some(b'"') => {
                    self.pos += 1;
                    return true;
                }
                Some(b'\\') => {
                    self.pos += 1;
                    match self.peek() {
                        Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => {
                            self.pos += 1
                        }
                        Some(b'u') => {
                            self.pos += 1;
                            for _ in 0..4 {
                                if !self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                                    return false;
                                }
                                self.pos += 1;
                            }
                        }
                        _ => return false,
                    }
                }
                Some(c) if c < 0x20 => return false,
                Some(_) => self.pos += 1,
            }
        }
    }

    fn key(&mut self) -> bool {
        self.skip_ws();
        if !(self.eat(b'"') && self.string()) {
            return false;
        }
        self.skip_ws();
        self.eat(b':')
    }

    /// `JSON.parse` acceptance, without recursion (V8's parser has no depth limit). Returns
    /// what kind of value the text holds.
    fn document(&mut self) -> Option<Top> {
        let mut stack: Vec<u8> = Vec::new();
        let mut top = None;
        'value: loop {
            self.skip_ws();
            let first = self.peek()?;
            top.get_or_insert(match first {
                b'{' | b'[' => Top::Container,
                b't' | b'f' | b'n' => Top::Literal,
                _ => Top::Scalar,
            });
            match first {
                b'{' | b'[' => {
                    self.pos += 1;
                    self.skip_ws();
                    let close = if first == b'{' { b'}' } else { b']' };
                    if !self.eat(close) {
                        if first == b'{' && !self.key() {
                            return None;
                        }
                        stack.push(first);
                        continue 'value;
                    }
                }
                b'"' => {
                    self.pos += 1;
                    if !self.string() {
                        return None;
                    }
                }
                b't' | b'f' | b'n' => {
                    if !(self.literal(b"true") || self.literal(b"false") || self.literal(b"null")) {
                        return None;
                    }
                }
                b'-' | b'0'..=b'9' => {
                    if !self.number() {
                        return None;
                    }
                }
                _ => return None,
            }
            loop {
                self.skip_ws();
                let Some(&open) = stack.last() else {
                    return (self.pos == self.b.len()).then_some(top?);
                };
                if self.eat(b',') {
                    if open == b'{' && !self.key() {
                        return None;
                    }
                    continue 'value;
                }
                if self.eat(if open == b'{' { b'}' } else { b']' }) {
                    stack.pop();
                    continue;
                }
                return None;
            }
        }
    }
}

/// Whether `s` is JSON that `JSON.parse` accepts and whose value is an object or an array
/// (`allow_primitives` adds `null`, `true` and `false`; `allow_any_value` takes any value).
/// Duplicate keys, `__proto__` keys, escaped lone surrogates and any depth are accepted, as
/// in JS.
///
/// ```
/// use validatorjs_rs::{is_json, JsonOptions};
/// assert!(is_json(r#"{"a":[1,2,{"b":null}]}"#, &JsonOptions::default()));
/// assert!(!is_json("{'a':1}", &JsonOptions::default()));
/// assert!(!is_json("true", &JsonOptions::default()));
/// assert!(is_json("true", &JsonOptions { allow_primitives: true, ..Default::default() }));
/// assert!(is_json("12", &JsonOptions { allow_any_value: true, ..Default::default() }));
/// ```
pub fn is_json(s: &str, options: &JsonOptions) -> bool {
    let Some(top) = (Parser {
        b: s.as_bytes(),
        pos: 0,
    })
    .document() else {
        return false;
    };
    options.allow_any_value
        || top == Top::Container
        || (options.allow_primitives && top == Top::Literal)
}
