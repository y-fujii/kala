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
    Let(Vec<u8>, usize, Box<Expr>),
    Set(Vec<u8>, usize, Box<Expr>),
    While(Box<Stmt>, Box<Stmt>),
    Continue,
    Break,
}

#[derive(Debug)]
pub enum Expr {
    Null,
    Word(Vec<u8>),
    Variable(Vec<u8>, usize),
    Subst(Box<Stmt>),
    Concat(Box<Expr>, Box<Expr>),
    Pair(Box<Expr>, Box<Expr>),
}

pub fn parse(input: &[u8]) -> Option<Box<Stmt>> {
    let mut lexer = lexer::Lexer::new(input);
    let stmt = parse_stmt_seq(&mut lexer);
    match lexer.peek() {
        Token::End => stmt,
        _ => None,
    }
}

// stmt_seq := stmt_pipe ";" stmt_seq
//           | stmt_pipe
fn parse_stmt_seq(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_stmt_pipe(lexer)?;
    if let Token::Semicolon = lexer.peek() {
        lexer.next();
        let rhs = parse_stmt_seq(lexer)?;
        Some(Box::new(Stmt::Seq(lhs, rhs)))
    } else {
        Some(lhs)
    }
}

// stmt_pipe := stmt_redir_out "|" stmt_pipe
//            | stmt_redir_out
fn parse_stmt_pipe(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_stmt_redir_out(lexer)?;
    if let Token::Pipe = lexer.peek() {
        lexer.next();
        let rhs = parse_stmt_pipe(lexer)?;
        Some(Box::new(Stmt::Pipe(lhs, rhs)))
    } else {
        Some(lhs)
    }
}

// stmt_redir_out := stmt_redir_out ">>" expr_pair
//                 | stmt_redir_out "|>" expr_pair
//                 | stmt_redir_in
fn parse_stmt_redir_out(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let mut lhs = parse_stmt_redir_in(lexer)?;
    loop {
        match lexer.peek() {
            Token::RedirA => {
                lexer.next();
                let rhs = parse_expr_pair(lexer)?;
                lhs = Box::new(Stmt::Redir(lhs, rhs, RedirMode::Append))
            }
            Token::RedirO => {
                lexer.next();
                let rhs = parse_expr_pair(lexer)?;
                lhs = Box::new(Stmt::Redir(lhs, rhs, RedirMode::Out))
            }
            _ => return Some(lhs),
        }
    }
}

// stmt_redir_in := expr ">|" stmt_redir_in
//                | stmt_prim
fn parse_stmt_redir_in(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    let lhs = parse_stmt_prim(lexer)?;
    if let Token::RedirI = lexer.peek() {
        lexer.next();
        let Stmt::Command(lhs) = *lhs else {
            return None;
        };
        let rhs = parse_stmt_redir_in(lexer)?;
        Some(Box::new(Stmt::Redir(rhs, lhs, RedirMode::In)))
    } else {
        Some(lhs)
    }
}

// stmt_prim := "let" WORD "=" expr_pair
//            | "while" stmt_pipe "{" stmt_seq "}"
//            | "continue"
//            | "break"
//            | expr_pair
fn parse_stmt_prim(lexer: &mut lexer::Lexer) -> Option<Box<Stmt>> {
    match lexer.peek() {
        t @ (Token::Let | Token::Set) => {
            lexer.next();
            let Token::Variable(lhs) = lexer.next() else {
                return None;
            };
            let Token::Equal = lexer.next() else {
                return None;
            };
            let rhs = parse_expr_pair(lexer)?;
            Some(Box::new(match t {
                Token::Let => Stmt::Let(lhs.into(), !0, rhs),
                Token::Set => Stmt::Set(lhs.into(), !0, rhs),
                _ => panic!(),
            }))
        }
        Token::While => {
            lexer.next();
            let cond = parse_stmt_pipe(lexer)?;
            let Token::BraceL = lexer.next() else {
                return None;
            };
            let body = parse_stmt_seq(lexer)?;
            let Token::BraceR = lexer.next() else {
                return None;
            };
            Some(Box::new(Stmt::While(cond, body)))
        }
        Token::Continue => {
            lexer.next();
            Some(Box::new(Stmt::Continue))
        }
        Token::Break => {
            lexer.next();
            Some(Box::new(Stmt::Break))
        }
        _ => {
            let expr = parse_expr_pair(lexer)?;
            Some(Box::new(Stmt::Command(expr)))
        }
    }
}

// expr_pair := expr_concat expr_pair
//            | epsilon
fn parse_expr_pair(lexer: &mut lexer::Lexer) -> Option<Box<Expr>> {
    if let Token::Word(_) | Token::Variable(_) | Token::BracketL = lexer.peek() {
        let lhs = parse_expr_concat(lexer)?;
        let rhs = parse_expr_pair(lexer)?;
        Some(Box::new(Expr::Pair(lhs, rhs)))
    } else {
        Some(Box::new(Expr::Null))
    }
}

// expr_concat := expr_prim "^" expr_concat
//              | expr_prim
fn parse_expr_concat(lexer: &mut lexer::Lexer) -> Option<Box<Expr>> {
    let lhs = parse_expr_prim(lexer)?;
    if let Token::Caret = lexer.peek() {
        lexer.next();
        let rhs = parse_expr_concat(lexer)?;
        Some(Box::new(Expr::Concat(lhs, rhs)))
    } else {
        Some(lhs)
    }
}

// expr_prim := WORD
//            | VARIABLE
//            | "[" stmt_seq "]"
fn parse_expr_prim(lexer: &mut lexer::Lexer) -> Option<Box<Expr>> {
    match lexer.peek() {
        Token::Word(s) => {
            lexer.next();
            Some(Box::new(Expr::Word(s.into())))
        }
        Token::Variable(s) => {
            lexer.next();
            Some(Box::new(Expr::Variable(s.into(), !0)))
        }
        Token::BracketL => {
            lexer.next();
            let stmt = parse_stmt_prim(lexer)?;
            let Token::BracketR = lexer.next() else {
                return None;
            };
            Some(Box::new(Expr::Subst(stmt)))
        }
        _ => None,
    }
}
