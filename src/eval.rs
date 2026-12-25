use crate::parser::Stmt;
use crate::*;
use std::os::{fd::FromRawFd, unix::ffi::OsStrExt};
use std::{cmp, env, error, ffi, fs, path, process};

pub struct Evaluator {
    cd_stack: Vec<path::PathBuf>, // cd_stack.len() >= 1.
    cd_index: usize,
}

struct Stdios(process::Stdio, process::Stdio, process::Stdio);

impl Evaluator {
    pub fn new() -> Result<Evaluator, Box<dyn error::Error>> {
        let cwd = env::current_dir()?;
        Ok(Evaluator {
            cd_stack: vec![cwd],
            cd_index: 0,
        })
    }

    pub fn eval(&mut self, stmt: &Stmt) -> Result<(), Box<dyn error::Error>> {
        let stdios = Stdios(
            unsafe { process::Stdio::from_raw_fd(libc::dup(0)) },
            unsafe { process::Stdio::from_raw_fd(libc::dup(1)) },
            unsafe { process::Stdio::from_raw_fd(libc::dup(2)) },
        );
        self.eval_stmt(stmt, stdios)
    }

    fn eval_stmt(&mut self, stmt: &Stmt, mut stdios: Stdios) -> Result<(), Box<dyn error::Error>> {
        match stmt {
            Stmt::Command(cmd, args) => self.eval_command(cmd, args, stdios),
            Stmt::Redir(stmt, path, mode) => {
                let path = ffi::OsStr::from_bytes(path);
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
                self.eval_stmt(stmt, stdios)
            }
            Stmt::Empty => Ok(()),
        }
    }

    fn eval_command(
        &mut self, cmd: &[u8], args: &[Vec<u8>], stdios: Stdios,
    ) -> Result<(), Box<dyn error::Error>> {
        // XXX: remove later.
        match cmd {
            b"cd" => {
                self.cd_stack.truncate(self.cd_index + 1);
                let cwd = env::current_dir()?;
                for arg in args {
                    self.cd_stack.push(cwd.join(ffi::OsStr::from_bytes(arg)));
                }
                self.cd_index = self.cd_stack.len() - 1;
                set_current_dir(&self.cd_stack[self.cd_index])?;
            }
            b"pd" => {
                self.cd_index = cmp::max(self.cd_index, 1) - 1;
                set_current_dir(&self.cd_stack[self.cd_index])?;
            }
            b"nd" => {
                self.cd_index = cmp::min(self.cd_index + 1, self.cd_stack.len() - 1);
                set_current_dir(&self.cd_stack[self.cd_index])?;
            }
            _ => {
                let mut proc = process::Command::new(ffi::OsStr::from_bytes(cmd));
                for arg in args {
                    proc.arg(ffi::OsStr::from_bytes(arg));
                }
                proc.stdin(stdios.0);
                proc.stdout(stdios.1);
                proc.stderr(stdios.2);
                if let Ok(mut child) = proc.spawn() {
                    child.wait()?;
                }
            }
        }
        Ok(())
    }
}

// XXX: remove later.
fn set_current_dir(dir: &path::Path) -> Result<(), Box<dyn error::Error>> {
    env::set_current_dir(dir)?;
    if let Ok(mut child) = process::Command::new("ls").spawn() {
        child.wait()?;
    }
    Ok(())
}
