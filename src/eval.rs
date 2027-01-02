use crate::parser::{Expr, Stmt};
use crate::*;
use std::{cmp, env, ffi, fs, io, os::fd, path, process, sync, thread};
use std::{io::BufRead, os::fd::AsFd, os::unix::ffi::OsStrExt};

pub struct Evaluator {
    dir_stack: sync::Mutex<DirStack>,
}

enum Error {
    Continue,
    Break,
    //Command(process::ExitStatus),
    Io(io::Error),
    Other,
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Error {
        Error::Io(e)
    }
}

// XXX
type Local = Vec<sync::Mutex<Vec<Vec<u8>>>>;

struct Stdios(fd::OwnedFd, fd::OwnedFd, fd::OwnedFd);

struct DirStack {
    stack: Vec<path::PathBuf>, // stack.len() >= 1.
    index: usize,
}

impl Stdios {
    fn try_clone(&self) -> io::Result<Stdios> {
        Ok(Stdios(
            self.0.try_clone()?,
            self.1.try_clone()?,
            self.2.try_clone()?,
        ))
    }
}

impl Evaluator {
    pub fn new() -> io::Result<Evaluator> {
        let cwd = env::current_dir()?;
        Ok(Evaluator {
            dir_stack: sync::Mutex::new(DirStack {
                stack: vec![cwd],
                index: 0,
            }),
        })
    }

    pub fn eval(&mut self, stmt: &Stmt) -> io::Result<()> {
        let stdios = Stdios(
            io::stdin().as_fd().try_clone_to_owned()?,
            io::stdout().as_fd().try_clone_to_owned()?,
            io::stderr().as_fd().try_clone_to_owned()?,
        );
        let mut local = Vec::new();
        // XXX
        for _ in 0..256 {
            local.push(sync::Mutex::new(Vec::new()));
        }
        match self.eval_stmt(stmt, &local, stdios) {
            Ok(()) => Ok(()),
            Err(Error::Other) => util::error(),
            Err(Error::Io(e)) => Err(e),
            Err(Error::Continue | Error::Break) => panic!(),
        }
    }

    fn eval_stmt(
        &self, mut root_stmt: &Stmt, local: &Local, mut stdios: Stdios,
    ) -> Result<(), Error> {
        // tail-call optimization by hand.
        loop {
            match root_stmt {
                Stmt::Command(expr) => {
                    // XXX
                    if let Expr::Null = **expr {
                        return Ok(());
                    }
                    let mut args = Vec::new();
                    self.eval_expr(&mut args, expr, local)?;
                    return self.eval_command(args, stdios);
                }
                Stmt::Redir(stmt, expr, mode) => {
                    let mut args = Vec::new();
                    self.eval_expr(&mut args, expr, local)?;
                    if args.len() != 1 {
                        return Err(Error::Other);
                    }
                    let path = ffi::OsStr::from_bytes(&args[0]);
                    match mode {
                        parser::RedirMode::In => stdios.0 = fs::File::open(path)?.into(),
                        parser::RedirMode::Out => stdios.1 = fs::File::create(path)?.into(),
                        parser::RedirMode::Append => {
                            stdios.1 = fs::File::options()
                                .append(true)
                                .create(true)
                                .open(path)?
                                .into()
                        }
                    };
                    root_stmt = stmt;
                }
                Stmt::Pipe(lhs, rhs) => {
                    let (rx, tx) = io::pipe()?;
                    let l_stdios = Stdios(stdios.0, tx.into(), stdios.2.try_clone()?);
                    let r_stdios = Stdios(rx.into(), stdios.1, stdios.2);
                    return thread::scope(|s| {
                        let t = s.spawn(|| self.eval_stmt(lhs, local, l_stdios));
                        let r_result = self.eval_stmt(rhs, local, r_stdios);
                        let l_result = t.join().unwrap();
                        l_result.and(r_result)
                    });
                }
                Stmt::Seq(lhs, rhs) => {
                    self.eval_stmt(lhs, local, stdios.try_clone()?)?;
                    root_stmt = rhs;
                }
                Stmt::Let(_, index, rhs) | Stmt::Set(_, index, rhs) => {
                    let mut vals = Vec::new();
                    self.eval_expr(&mut vals, rhs, local)?;
                    if vals.len() != 1 {
                        return Err(Error::Other);
                    }
                    *local[*index].lock().unwrap() = vals;
                    return Ok(());
                }
                Stmt::While(cond, body) => {
                    while let Ok(()) = self.eval_stmt(cond, local, stdios.try_clone()?) {
                        match self.eval_stmt(body, local, stdios.try_clone()?) {
                            Ok(()) => (),
                            Err(Error::Continue) => continue,
                            Err(Error::Break) => break,
                            Err(e) => return Err(e),
                        }
                    }
                    return Ok(());
                }
                Stmt::Continue => {
                    return Err(Error::Continue);
                }
                Stmt::Break => {
                    return Err(Error::Break);
                }
            }
        }
    }

    fn eval_expr(&self, dst: &mut Vec<Vec<u8>>, expr: &Expr, local: &Local) -> Result<(), Error> {
        match expr {
            Expr::Null => (),
            Expr::Word(s) => dst.push(s.clone()),
            Expr::Variable(_, index) => {
                let vals = local[*index].lock().unwrap();
                dst.extend(vals.iter().cloned());
            }
            Expr::Pair(lhs, rhs) => {
                self.eval_expr(dst, lhs, local)?;
                self.eval_expr(dst, rhs, local)?;
            }
            Expr::Concat(lhs, rhs) => {
                let mut l_vals = Vec::new();
                self.eval_expr(&mut l_vals, lhs, local)?;
                let mut r_vals = Vec::new();
                self.eval_expr(&mut r_vals, rhs, local)?;
                for lv in l_vals.iter() {
                    for rv in r_vals.iter() {
                        let mut v = Vec::with_capacity(lv.len() + rv.len());
                        v.extend(lv);
                        v.extend(rv);
                        dst.push(v);
                    }
                }
            }
            Expr::Subst(stmt) => {
                let (rx, tx) = io::pipe()?;
                let stdios = Stdios(
                    fs::File::open("/dev/null")?.into(),
                    tx.into(),
                    fs::File::create("/dev/null")?.into(),
                );
                thread::scope(|s| {
                    let t = s.spawn(|| {
                        for e in io::BufReader::new(rx).split(b'\n') {
                            dst.push(e?);
                        }
                        Ok(())
                    });
                    let stmt_result = self.eval_stmt(stmt, local, stdios);
                    let pipe_result = t.join().unwrap();
                    pipe_result.and(stmt_result)
                })?;
            }
        }
        Ok(())
    }

    fn eval_command(&self, args: Vec<Vec<u8>>, stdios: Stdios) -> Result<(), Error> {
        if args.len() < 1 {
            return Err(Error::Other);
        }
        match &*args[0] {
            b"cd" => {
                let mut dirs = self.dir_stack.lock().unwrap();
                let index = dirs.index;
                dirs.stack.truncate(index + 1);
                let cwd = env::current_dir()?;
                for arg in args[1..].iter() {
                    dirs.stack.push(cwd.join(ffi::OsStr::from_bytes(arg)));
                }
                dirs.index = dirs.stack.len() - 1;
                env::set_current_dir(&dirs.stack[dirs.index])?;
            }
            b"pd" => {
                let mut dirs = self.dir_stack.lock().unwrap();
                dirs.index = cmp::max(dirs.index, 1) - 1;
                env::set_current_dir(&dirs.stack[dirs.index])?;
            }
            b"nd" => {
                let mut dirs = self.dir_stack.lock().unwrap();
                dirs.index = cmp::min(dirs.index + 1, dirs.stack.len() - 1);
                env::set_current_dir(&dirs.stack[dirs.index])?;
            }
            cmd => {
                let mut proc = process::Command::new(ffi::OsStr::from_bytes(cmd));
                for arg in args[1..].iter() {
                    proc.arg(ffi::OsStr::from_bytes(arg));
                }
                proc.stdin(stdios.0);
                proc.stdout(stdios.1);
                proc.stderr(stdios.2);
                let status = proc.spawn()?.wait()?;
                if !status.success() {
                    //return Err(Error::Command(status));
                    return Err(Error::Other);
                }
            }
        }
        Ok(())
    }
}
