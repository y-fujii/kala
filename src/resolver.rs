use crate::parser::{Expr, Stmt};

// XXX
type Scope = Vec<(Vec<u8>, usize)>;

pub fn resolve(stmt: &mut Stmt) -> Option<()> {
    let mut scope = Vec::new();
    resolve_stmt(stmt, &mut scope, false)
}

fn resolve_stmt(stmt: &mut Stmt, scope: &mut Scope, in_loop: bool) -> Option<()> {
    match stmt {
        Stmt::Command(expr) => {
            resolve_expr(expr, scope)?;
        }
        Stmt::Redir(stmt, expr, _) => {
            resolve_expr(expr, scope)?;
            resolve_stmt(stmt, scope, in_loop)?;
        }
        Stmt::Pipe(lhs, rhs) => {
            let len = scope.len();
            resolve_stmt(lhs, scope, false)?;
            scope.truncate(len);
            resolve_stmt(rhs, scope, false)?;
            scope.truncate(len);
        }
        Stmt::Seq(lhs, rhs) => {
            resolve_stmt(lhs, scope, in_loop)?;
            resolve_stmt(rhs, scope, in_loop)?;
        }
        Stmt::While(cond, body) => {
            let len = scope.len();
            resolve_stmt(cond, scope, in_loop)?;
            resolve_stmt(body, scope, true)?;
            scope.truncate(len);
        }
        Stmt::Let(label, index, rhs) => {
            resolve_expr(rhs, scope)?;
            *index = scope.len();
            scope.push((label.clone(), *index));
        }
        Stmt::Set(label, index, rhs) => {
            resolve_expr(rhs, scope)?;
            *index = find_variable(label, scope)?;
        }
        Stmt::Continue | Stmt::Break => {
            if !in_loop {
                return None;
            }
        }
    }
    Some(())
}

fn resolve_expr(expr: &mut Expr, scope: &mut Scope) -> Option<()> {
    match expr {
        Expr::Null | Expr::Word(_) => (),
        Expr::Variable(label, index) => {
            *index = find_variable(label, scope)?;
        }
        Expr::Subst(stmt) => {
            let len = scope.len();
            resolve_stmt(stmt, scope, false)?;
            scope.truncate(len);
        }
        Expr::Concat(lhs, rhs) | Expr::Pair(lhs, rhs) => {
            resolve_expr(lhs, scope)?;
            resolve_expr(rhs, scope)?;
        }
    }
    Some(())
}

fn find_variable(label: &[u8], scope: &Scope) -> Option<usize> {
    let (_, v) = scope.iter().rev().find(|(k, _)| k == label)?;
    Some(*v)
}
