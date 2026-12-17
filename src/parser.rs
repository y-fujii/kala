use crate::*;

#[derive(Debug)]
pub enum Statement {
    Empty,
    Command(Vec<String>),
}

pub fn parse(input: &str) -> Option<Statement> {
    let mut lexer = lexer::Lexer::new(input);
    if let Some(s) = lexer.get_str() {
        let mut stmt = Vec::new();
        stmt.push(s.into());
        while let Some(s) = lexer.get_str() {
            stmt.push(s.into());
        }
        if !lexer.is_eof() {
            return None;
        }
        Some(Statement::Command(stmt))
    } else {
        Some(Statement::Empty)
    }
}
