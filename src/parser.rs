use crate::lexer::Token;
use crate::*;

#[derive(Debug)]
pub enum RedirMode {
    In,
    Out,
    Append,
}

#[derive(Debug)]
pub enum Stmt {
    Empty,
    Command(Vec<u8>, Vec<Vec<u8>>),
    Redir(Box<Stmt>, Vec<u8>, RedirMode),
    Pipe(Box<Stmt>, Box<Stmt>),
}

pub fn parse(input: &[u8]) -> Option<Box<Stmt>> {
    let mut lexer = lexer::Lexer::new(input);
    let stmt = parse_pipe(&mut lexer);
    match lexer.peek() {
        Token::End => stmt,
        _ => None,
    }
}

// stmt_pipe := stmt_redir_out "|" stmt_pipe
//            | stmt_redir_out
fn parse_pipe(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_redir_out(lexer)?;
    match lexer.peek() {
        Token::Pipe => {
            lexer.next();
            let rhs = parse_pipe(lexer)?;
            Some(Box::new(Stmt::Pipe(lhs, rhs)))
        }
        _ => Some(lhs),
    }
}

// stmt_redir_out := stmt_redir_out "|>>" expr
//                 | stmt_redir_out "|>" expr
//                 | stmt_redir_in
fn parse_redir_out(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let mut stmt = parse_redir_in(lexer)?;
    loop {
        match lexer.peek() {
            Token::RedirA => {
                lexer.next();
                let Token::Word(rhs) = lexer.next() else {
                    return None;
                };
                stmt = Box::new(Stmt::Redir(stmt, rhs, RedirMode::Append))
            }
            Token::RedirO => {
                lexer.next();
                let Token::Word(rhs) = lexer.next() else {
                    return None;
                };
                stmt = Box::new(Stmt::Redir(stmt, rhs, RedirMode::Out))
            }
            _ => return Some(stmt),
        }
    }
}

// stmt_redir_in := expr ">|" stmt_redir_in
//                | stmt_command
fn parse_redir_in(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_command(lexer)?;
    match lexer.peek() {
        Token::RedirI => {
            lexer.next();
            let Stmt::Command(lhs, rest) = *lhs else {
                return None;
            };
            if rest.len() > 0 {
                return None;
            }
            let rhs = parse_redir_in(lexer)?;
            Some(Box::new(Stmt::Redir(rhs, lhs, RedirMode::In)))
        }
        _ => Some(lhs),
    }
}

// stmt_command := expr expr_list
// expr_list := expr_list expr
//            | epsilon
fn parse_command(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let Token::Word(cmd) = lexer.next() else {
        return Some(Box::new(Stmt::Empty));
    };
    let mut args = Vec::new();
    while let Token::Word(s) = lexer.peek() {
        lexer.next();
        args.push(s.into());
    }
    Some(Box::new(Stmt::Command(cmd, args)))
}
