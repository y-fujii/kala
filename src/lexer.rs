pub struct Lexer<'a> {
    input: &'a str,
    index: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input: input,
            index: 0,
        }
    }

    pub fn get_str(&mut self) -> Option<&str> {
        self.skip_whitespace();

        //if let Some(b'"') = self.input.get(self.index) {
        if self.input[self.index..].starts_with("\"") {
            for (i, c) in self.input[self.index + 1..].char_indices() {
                if c == '"' {
                    let s = &self.input[self.index + 1..self.index + i + 1];
                    self.index += i + 1;
                    return Some(s);
                }
            }
            None
        } else if !self.is_eof() {
            for (i, c) in self.input[self.index..].char_indices() {
                if c.is_ascii_whitespace() {
                    let s = &self.input[self.index..self.index + i];
                    self.index += i;
                    return Some(s);
                }
            }
            let s = &self.input[self.index..];
            self.index = self.input.len();
            Some(s)
        } else {
            None
        }
    }

    pub fn is_eof(&self) -> bool {
        self.index >= self.input.len()
    }

    fn is_whitespace(&self) -> bool {
        match self.input[self.index..].chars().next() {
            Some(' ') | Some('\t') => true,
            _ => false,
        }
    }

    fn skip_whitespace(&mut self) {
        while self.is_whitespace() {
            self.index += 1;
        }
    }
}
