use crate::parser::{Expr, Stmt};

// XXX
type Scope = Vec<(Vec<u8>, usize)>;

pub fn resolve(stmt: &mut Stmt) -> Option<()> {
    let mut scope = Vec::new();
    resolve_stmt(stmt, &mut scope)
}

fn resolve_stmt(stmt: &mut Stmt, scope: &mut Scope) -> Option<()> {
    match stmt {
        Stmt::Command(expr) => {
            resolve_expr(expr, scope)?;
        }
        Stmt::Redir(stmt, expr, _) => {
            resolve_expr(expr, scope)?;
            resolve_stmt(stmt, scope)?;
        }
        Stmt::Pipe(lhs, rhs) => {
            let len = scope.len();
            resolve_stmt(lhs, scope)?;
            scope.truncate(len);
            resolve_stmt(rhs, scope)?;
            scope.truncate(len);
        }
        Stmt::Seq(lhs, rhs) | Stmt::While(lhs, rhs) => {
            resolve_stmt(lhs, scope)?;
            resolve_stmt(rhs, scope)?;
        }
        Stmt::Let(label, index, rhs) => {
            resolve_expr(rhs, scope)?;
            *index = scope.len();
            scope.push((label.clone(), *index));
        }
        Stmt::Continue | Stmt::Break => {
        }
    }
    Some(())
}

fn resolve_expr(expr: &mut Expr, scope: &mut Scope) -> Option<()> {
    match expr {
        Expr::Null | Expr::Word(_) => (),
        Expr::Variable(label, index) => {
            let (_, v) = scope.iter().rev().find(|(k, _)| k == label)?;
            *index = *v;
        }
        Expr::Subst(stmt) => {
            let len = scope.len();
            resolve_stmt(stmt, scope)?;
            scope.truncate(len);
        }
        Expr::Concat(lhs, rhs) | Expr::Pair(lhs, rhs) => {
            resolve_expr(lhs, scope)?;
            resolve_expr(rhs, scope)?;
        }
    }
    Some(())
}
