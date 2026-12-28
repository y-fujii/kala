use std::mem;

pub enum Token<'a> {
    Word(&'a [u8]),
    RedirI,
    RedirO,
    RedirA,
    Pipe,
    Semicolon,
    BracketL,
    BracketR,
    Hat,
    Lt,
    End,
}

pub struct Lexer<'a> {
    input: &'a [u8],
    caret: bool,
    index: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        Lexer {
            input: input,
            caret: false,
            index: 0,
        }
    }

    pub fn peek(&mut self) -> Token<'a> {
        // XXX
        let caret = self.caret;
        let index = self.index;
        let token = self.next();
        self.caret = caret;
        self.index = index;
        token
    }

    pub fn next(&mut self) -> Token<'a> {
        self.skip_space();

        match self.peek_char() {
            None => Token::End,
            Some(b'>') => {
                self.index += 1;
                match self.peek_char() {
                    Some(b'>') => {
                        self.index += 1;
                        Token::RedirA
                    }
                    Some(b'|') => {
                        self.index += 1;
                        Token::RedirI
                    }
                    _ => Token::Lt,
                }
            }
            Some(b'|') => {
                self.index += 1;
                match self.peek_char() {
                    Some(b'>') => {
                        self.index += 1;
                        Token::RedirO
                    }
                    _ => Token::Pipe,
                }
            }
            Some(b'[') => {
                if mem::replace(&mut self.caret, false) {
                    Token::Hat
                } else {
                    self.index += 1;
                    Token::BracketL
                }
            }
            Some(b']') => {
                self.index += 1;
                self.caret = true;
                Token::BracketR
            }
            Some(b';') | Some(b'\n') => {
                self.index += 1;
                Token::Semicolon
            }
            Some(b'^') => {
                self.index += 1;
                Token::Hat
            }
            Some(b'"') => {
                if mem::replace(&mut self.caret, false) {
                    Token::Hat
                } else {
                    let s = self.get_quoted();
                    self.caret = true;
                    Token::Word(s)
                }
            }
            Some(_) => {
                if mem::replace(&mut self.caret, false) {
                    Token::Hat
                } else {
                    let s = self.get_word();
                    self.caret = true;
                    Token::Word(s)
                }
            }
        }
    }

    fn get_quoted(&mut self) -> &'a [u8] {
        self.index += 1;
        let bgn = self.index;
        while let Some(c) = self.peek_char() {
            if c == b'"' {
                let s = &self.input[bgn..self.index];
                self.index += 1;
                return s;
            }
            self.index += 1;
        }
        // allow unclosed quotes.
        &self.input[bgn..self.index]
    }

    fn get_word(&mut self) -> &'a [u8] {
        let bgn = self.index;
        while let Some(c) = self.peek_char() {
            if let b' ' | b'\t' | b'\n' | b'>' | b'|' | b'[' | b']' | b';' | b'^' | b'"' = c {
                break;
            }
            self.index += 1;
        }
        &self.input[bgn..self.index]
    }

    fn skip_space(&mut self) {
        while let Some(b' ' | b'\t') = self.peek_char() {
            self.caret = false;
            self.index += 1;
        }
    }

    fn peek_char(&self) -> Option<u8> {
        self.input.get(self.index).copied()
    }
}
