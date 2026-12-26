//! Just enough JSON to read GitHub's release and tag lists without adding a
//! dependency. Release notes are free text, so the documents are parsed properly
//! rather than searched for `"tag_name"`.

/// Nesting deeper than this is rejected (GitHub's lists use four levels).
const MAX_DEPTH: u32 = 32;

#[derive(Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    /// The digits are never needed.
    Number,
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }
}

/// `None` unless `text` is exactly one JSON value.
pub fn parse(text: &str) -> Option<Value> {
    let mut parser = Parser { text, at: 0 };
    let value = parser.value(0)?;
    parser.whitespace();
    (parser.at == text.len()).then_some(value)
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.at += 1;
        }
        found
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn value(&mut self, depth: u32) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.whitespace();
        match self.peek()? {
            b'{' => self.object(depth),
            b'[' => self.array(depth),
            b'"' => self.string().map(Value::String),
            b't' => self.word("true", Value::Bool(true)),
            b'f' => self.word("false", Value::Bool(false)),
            b'n' => self.word("null", Value::Null),
            b'-' | b'0'..=b'9' => {
                while matches!(
                    self.peek(),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.at += 1;
                }
                Some(Value::Number)
            }
            _ => None,
        }
    }

    fn word(&mut self, word: &str, value: Value) -> Option<Value> {
        if !self.text.as_bytes()[self.at..].starts_with(word.as_bytes()) {
            return None;
        }
        self.at += word.len();
        Some(value)
    }

    fn object(&mut self, depth: u32) -> Option<Value> {
        self.at += 1;
        let mut fields = Vec::new();
        self.whitespace();
        if self.eat(b'}') {
            return Some(Value::Object(fields));
        }
        loop {
            self.whitespace();
            if self.peek()? != b'"' {
                return None;
            }
            let key = self.string()?;
            self.whitespace();
            if !self.eat(b':') {
                return None;
            }
            fields.push((key, self.value(depth + 1)?));
            self.whitespace();
            if self.eat(b'}') {
                return Some(Value::Object(fields));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }

    fn array(&mut self, depth: u32) -> Option<Value> {
        self.at += 1;
        let mut items = Vec::new();
        self.whitespace();
        if self.eat(b']') {
            return Some(Value::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.whitespace();
            if self.eat(b']') {
                return Some(Value::Array(items));
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }

    /// Called with the opening quote under the cursor.
    fn string(&mut self) -> Option<String> {
        self.at += 1;
        let mut out = String::new();
        loop {
            // `"` and `\` are ASCII, so both ends of the run are char boundaries.
            let start = self.at;
            while !matches!(self.peek()?, b'"' | b'\\') {
                self.at += 1;
            }
            out.push_str(&self.text[start..self.at]);
            if self.eat(b'"') {
                return Some(out);
            }
            self.at += 1;
            let escape = self.peek()?;
            self.at += 1;
            out.push(match escape {
                b'"' => '"',
                b'\\' => '\\',
                b'/' => '/',
                b'b' => '\u{8}',
                b'f' => '\u{c}',
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'u' => self.unicode()?,
                _ => return None,
            });
        }
    }

    /// The part after `\u`, joining surrogate pairs.
    fn unicode(&mut self) -> Option<char> {
        let first = self.hex4()?;
        if (0xD800..0xDC00).contains(&first) {
            let back = self.at;
            if self.eat(b'\\') && self.eat(b'u') {
                if let Some(second @ 0xDC00..=0xDFFF) = self.hex4() {
                    return char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00));
                }
            }
            self.at = back;
        }
        Some(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    fn hex4(&mut self) -> Option<u32> {
        let digits = self.text.get(self.at..self.at + 4)?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        self.at += 4;
        u32::from_str_radix(digits, 16).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_values_and_escapes() {
        let doc =
            parse(r#" [ {"a": "q\"\\\/\n\t", "b": [true, false, null, -1.5e+3], "c": {}} ] "#)
                .unwrap();
        let Value::Array(items) = &doc else {
            panic!("not an array")
        };
        assert_eq!(
            items[0].get("a").and_then(Value::as_str),
            Some("q\"\\/\n\t")
        );
        assert_eq!(
            items[0].get("b"),
            Some(&Value::Array(vec![
                Value::Bool(true),
                Value::Bool(false),
                Value::Null,
                Value::Number
            ]))
        );
        assert_eq!(items[0].get("c"), Some(&Value::Object(Vec::new())));
        assert_eq!(items[0].get("missing"), None);
    }

    #[test]
    fn reads_unicode_escapes_and_raw_utf8() {
        let text = |json: &str| parse(json).and_then(|v| v.as_str().map(str::to_string));
        assert_eq!(text(r#""\u0219i \ud83c\udfb5""#).unwrap(), "și 🎵");
        assert_eq!(text(r#""ă 🎵""#).unwrap(), "ă 🎵");
        assert_eq!(text(r#""\ud83cx\ud83c\n""#).unwrap(), "\u{fffd}x\u{fffd}\n");
    }

    #[test]
    fn rejects_what_is_not_one_json_value() {
        for bad in [
            "",
            "[",
            "[1,]",
            "[1] x",
            "{\"a\" 1}",
            "{\"a\":1,}",
            "\"open",
            "\"\\q\"",
            "\"\\u+12f\"",
            "nul",
            "<html></html>",
        ] {
            assert_eq!(parse(bad), None, "{bad:?}");
        }
        assert_eq!(parse(&"[".repeat(100_000)), None);
    }
}
