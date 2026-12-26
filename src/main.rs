mod editor;
mod eval;
mod lexer;
mod parser;
mod util;
use std::{env, error, ffi, io, mem, ptr};
use std::{io::Read, io::Write, os::unix::ffi::OsStrExt};

fn main() -> Result<(), Box<dyn error::Error>> {
    let mut evaluator = eval::Evaluator::new()?;
    let mut editor = editor::Editor::new()?;
    loop {
        let line = match editor.readline()? {
            editor::Info::CtrlC => continue,
            editor::Info::CtrlD => return Ok(()),
            editor::Info::Line(line) => line,
        };
        let Some(ast) = parser::parse(&line) else {
            eprintln!("Syntax error.");
            continue;
        };
        #[cfg(debug_assertions)]
        dbg!(&ast);

        let (mut rx, mut tx) = io::pipe()?;
        let pid = util::check_syscall(unsafe { libc::fork() })?;
        if pid == 0 {
            mem::drop(rx);
            unsafe {
                let sa = libc::sigaction {
                    sa_sigaction: libc::SIG_DFL,
                    ..mem::zeroed()
                };
                util::check_syscall(libc::sigaction(libc::SIGINT, &sa, ptr::null_mut()))?;
            }

            if let Err(err) = evaluator.eval(&ast) {
                eprintln!("{}", err);
            }

            tx.write_all(env::current_dir()?.as_os_str().as_bytes())?;
            return Ok(());
        }

        mem::drop(tx);
        let mut buf = Vec::new();
        rx.read_to_end(&mut buf)?;
        if buf.len() > 0 {
            env::set_current_dir(ffi::OsStr::from_bytes(&buf))?;
        }

        let mut status = 0;
        unsafe { libc::waitpid(pid, &mut status, 0) };
    }
}
