use std::mem;

pub enum Token<'a> {
    Word(&'a [u8]),
    Variable(&'a [u8]),
    RedirI,
    RedirO,
    RedirA,
    Pipe,
    Semicolon,
    BracketL,
    BracketR,
    BraceL,
    BraceR,
    Caret,
    Equal,
    Let,
    Set,
    While,
    Continue,
    Break,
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
            Some(b'[') => {
                if mem::replace(&mut self.caret, false) {
                    Token::Caret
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
            Some(b'{') => {
                self.index += 1;
                self.caret = false;
                Token::BraceL
            }
            Some(b'}') => {
                self.index += 1;
                self.caret = false;
                Token::BraceR
            }
            Some(b';') | Some(b'\n') => {
                self.index += 1;
                self.caret = false;
                Token::Semicolon
            }
            Some(b'^') => {
                self.index += 1;
                self.caret = false;
                Token::Caret
            }
            Some(b'$') => {
                if mem::replace(&mut self.caret, false) {
                    Token::Caret
                } else {
                    self.index += 1;
                    let s = self.get_until(|c| !c.is_ascii_alphanumeric() && c != b'_');
                    self.caret = true;
                    Token::Variable(s)
                }
            }
            Some(b'"') => {
                if mem::replace(&mut self.caret, false) {
                    Token::Caret
                } else {
                    let s = self.get_until(|c| c == b'"');
                    // allow unclosed quotes.
                    if self.index < self.input.len() {
                        self.index += 1;
                    }
                    self.caret = true;
                    Token::Word(s)
                }
            }
            Some(_) => {
                if mem::replace(&mut self.caret, false) {
                    Token::Caret
                } else {
                    let terms = [b'\t', b'\n', b' ', b'"', b'$', b';', b'[', b']', b'^'];
                    match self.get_until(|c| terms.binary_search(&c).is_ok()) {
                        b">>" => Token::RedirA,
                        b">|" => Token::RedirI,
                        b"|>" => Token::RedirO,
                        b"|" => Token::Pipe,
                        b"=" => Token::Equal,
                        b"let" => Token::Let,
                        b"set" => Token::Set,
                        b"while" => Token::While,
                        b"continue" => Token::Continue,
                        b"break" => Token::Break,
                        s => {
                            self.caret = true;
                            Token::Word(s)
                        }
                    }
                }
            }
        }
    }

    fn get_until<T: Fn(u8) -> bool>(&mut self, f: T) -> &'a [u8] {
        let bgn = self.index;
        while let Some(c) = self.peek_char() {
            if f(c) {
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
