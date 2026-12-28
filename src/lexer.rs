#[derive(Debug)]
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
    End,
    Invalid,
}

pub struct Lexer<'a> {
    input: &'a [u8],
    index: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        Lexer {
            input: input,
            index: 0,
        }
    }

    pub fn peek(&mut self) -> Token<'a> {
        let index = self.index;
        let token = self.next();
        self.index = index;
        token
    }

    pub fn next(&mut self) -> Token<'a> {
        self.skip_space();

        match self.peek_char() {
            None => Token::End,
            Some(b'[') => {
                self.index += 1;
                Token::BracketL
            }
            Some(b']') => {
                self.index += 1;
                Token::BracketR
            }
            Some(b'"') => {
                self.index += 1;
                let bgn = self.index;
                loop {
                    match self.peek_char() {
                        Some(b'"') => break,
                        None => return Token::Invalid,
                        _ => self.index += 1,
                    }
                }
                let word = &self.input[bgn..self.index];
                self.index += 1;
                Token::Word(word)
            }
            Some(_) => match self.get_word() {
                b">>" => Token::RedirA,
                b"|>" => Token::RedirO,
                b">|" => Token::RedirI,
                b"|" => Token::Pipe,
                b";" => Token::Semicolon,
                b"^" => Token::Hat,
                s => Token::Word(s),
            },
        }
    }

    fn get_word(&mut self) -> &'a [u8] {
        let bgn = self.index;
        while let Some(c) = self.peek_char() {
            if let b' ' | b'\t' | b'\n' | b'[' | b']' = c {
                break;
            }
            self.index += 1;
        }
        &self.input[bgn..self.index]
    }

    fn skip_space(&mut self) {
        while let Some(b' ' | b'\t') = self.peek_char() {
            self.index += 1;
        }
    }

    fn peek_char(&self) -> Option<u8> {
        self.input.get(self.index).copied()
    }
}
