pub enum VdfValue {
    String(String),
    Table(Vec<VdfEntry>),
}

pub struct VdfEntry {
    pub key: String,
    pub value: VdfValue,
}

struct Parser {
    bytes: Vec<u8>,
    cursor: usize,
}

pub fn parse(content: &str) -> Option<VdfEntry> {
    let mut parser = Parser {
        bytes: content.as_bytes().to_vec(),
        cursor: 0,
    };

    parser.parse_entry()
}

impl Parser {
    fn skip_whitespace_and_comments(&mut self) {
        loop {
            self.skip_whitespace();

            if self.remaining().starts_with(b"//") {
                self.advance_to_line_end();
                continue;
            }

            break;
        }
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(|byte| byte.is_ascii_whitespace()) {
            self.cursor += 1;
        }
    }

    fn advance_to_line_end(&mut self) {
        while self.peek().is_some_and(|byte| byte != b'\n') {
            self.cursor += 1;
        }
    }

    fn parse_entry(&mut self) -> Option<VdfEntry> {
        self.skip_whitespace_and_comments();

        let key = self.parse_string()?;
        self.skip_whitespace_and_comments();

        let value = if self.peek() == Some(b'{') {
            self.cursor += 1;
            self.parse_table()?
        } else {
            VdfValue::String(self.parse_string()?)
        };

        Some(VdfEntry { key, value })
    }

    fn parse_table(&mut self) -> Option<VdfValue> {
        let mut entries = Vec::new();

        loop {
            self.skip_whitespace_and_comments();

            match self.peek() {
                None => break,
                Some(b'}') => {
                    self.cursor += 1;
                    break;
                }
                Some(_) => entries.push(self.parse_entry()?),
            }
        }

        Some(VdfValue::Table(entries))
    }

    fn parse_string(&mut self) -> Option<String> {
        self.skip_whitespace_and_comments();

        if self.peek() != Some(b'"') {
            return None;
        }

        self.cursor += 1;

        let mut result = String::new();

        loop {
            let byte = self.peek()?;

            match byte {
                b'"' => {
                    self.cursor += 1;
                    break;
                }
                b'\\' => {
                    self.cursor += 1;
                    let escaped = self.peek()?;
                    self.cursor += 1;
                    result.push(escaped as char);
                }
                _ => {
                    self.cursor += 1;
                    result.push(byte as char);
                }
            }
        }

        Some(result)
    }

    fn remaining(&self) -> &[u8] {
        &self.bytes[self.cursor..]
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.cursor).copied()
    }
}

impl VdfEntry {
    pub fn string(&self, key: &str) -> Option<&str> {
        match &self.value {
            VdfValue::Table(entries) => {
                entries
                    .iter()
                    .find(|entry| entry.key == key)
                    .and_then(|entry| match &entry.value {
                        VdfValue::String(value) => Some(value.as_str()),
                        VdfValue::Table(_) => None,
                    })
            }
            VdfValue::String(_) => None,
        }
    }
}
