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
    Command(Box<Expr>),
    Redir(Box<Stmt>, Box<Expr>, RedirMode),
    Pipe(Box<Stmt>, Box<Stmt>),
    Seq(Box<Stmt>, Box<Stmt>),
}

#[derive(Debug)]
pub enum Expr {
    Null,
    Word(Vec<u8>),
    Pair(Box<Expr>, Box<Expr>),
}

pub fn parse(input: &[u8]) -> Option<Box<Stmt>> {
    let mut lexer = lexer::Lexer::new(input);
    let stmt = parse_seq(&mut lexer);
    match lexer.peek() {
        Token::End => stmt,
        _ => None,
    }
}

// stmt_seq := stmt_pipe ";" stmt_seq
//           | stmt_pipe
fn parse_seq(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_pipe(lexer)?;
    if let Token::Semicolon = lexer.peek() {
        lexer.next();
        let rhs = parse_seq(lexer)?;
        Some(Box::new(Stmt::Seq(lhs, rhs)))
    } else {
        Some(lhs)
    }
}

// stmt_pipe := stmt_redir_out "|" stmt_pipe
//            | stmt_redir_out
fn parse_pipe(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_redir_out(lexer)?;
    if let Token::Pipe = lexer.peek() {
        lexer.next();
        let rhs = parse_pipe(lexer)?;
        Some(Box::new(Stmt::Pipe(lhs, rhs)))
    } else {
        Some(lhs)
    }
}

// stmt_redir_out := stmt_redir_out "|>>" expr
//                 | stmt_redir_out "|>" expr
//                 | stmt_redir_in
fn parse_redir_out(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let mut lhs = parse_redir_in(lexer)?;
    loop {
        match lexer.peek() {
            Token::RedirA => {
                lexer.next();
                let rhs = parse_expr(lexer)?;
                lhs = Box::new(Stmt::Redir(lhs, rhs, RedirMode::Append))
            }
            Token::RedirO => {
                lexer.next();
                let rhs = parse_expr(lexer)?;
                lhs = Box::new(Stmt::Redir(lhs, rhs, RedirMode::Out))
            }
            _ => return Some(lhs),
        }
    }
}

// stmt_redir_in := expr ">|" stmt_redir_in
//                | stmt_simple
fn parse_redir_in(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_simple(lexer)?;
    if let Token::RedirI = lexer.peek() {
        lexer.next();
        let Stmt::Command(lhs) = *lhs else {
            return None;
        };
        let rhs = parse_redir_in(lexer)?;
        Some(Box::new(Stmt::Redir(rhs, lhs, RedirMode::In)))
    } else {
        Some(lhs)
    }
}

// stmt_simple := expr
fn parse_simple(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let expr = parse_expr(lexer)?;
    Some(Box::new(Stmt::Command(expr)))
}

// expr := WORD expr
//       | epsilon
fn parse_expr(lexer: &mut lexer::Lexer) -> Option<Box<Expr>> {
    if let Token::Word(w) = lexer.peek() {
        lexer.next();
        let lhs = Box::new(Expr::Word(w));
        let rhs = parse_expr(lexer)?;
        Some(Box::new(Expr::Pair(lhs, rhs)))
    } else {
        Some(Box::new(Expr::Null))
    }
}
