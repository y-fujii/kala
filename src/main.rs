mod editor;
mod eval;
mod lexer;
mod parser;
mod resolver;
mod util;
use std::{env, error, ffi, io, mem, os::fd, path, process};
use std::{io::Read, io::Write, os::fd::FromRawFd, os::fd::IntoRawFd, os::unix::ffi::OsStrExt};

static mut CHILD_PIPE_FD: fd::RawFd = -1;

fn on_parent_sigint(_: i32) {}

fn on_child_sigtstp(_: i32) {
    unsafe {
        if CHILD_PIPE_FD >= 0 {
            libc::close(CHILD_PIPE_FD);
            CHILD_PIPE_FD = -1;
        }
        libc::raise(libc::SIGSTOP);
    };
}

fn main() -> Result<(), Box<dyn error::Error>> {
    util::sigaction_simple(libc::SIGINT, on_parent_sigint as *const () as usize)?;
    util::sigaction_simple(libc::SIGTSTP, libc::SIG_IGN)?;
    util::sigaction_simple(libc::SIGPIPE, libc::SIG_IGN)?;

    let mut working_dir = env::current_dir()?;
    let mut evaluator = eval::Evaluator::new()?;
    let mut editor = editor::Editor::new()?;
    loop {
        let line = match editor.read_line(b"| ")? {
            editor::Info::CtrlC => continue,
            editor::Info::CtrlD => return Ok(()),
            editor::Info::Line(line) => line,
        };
        let Some(mut ast) = parser::parse(&line) else {
            eprintln!("Syntax error.");
            continue;
        };
        if let None = resolver::resolve(&mut ast) {
            eprintln!("Resolve error.");
            continue;
        }
        #[cfg(debug_assertions)]
        dbg!(&ast);

        let (mut rx, tx) = io::pipe()?;
        let pid = util::check_syscall(unsafe { libc::fork() })?;
        if pid == 0 {
            mem::drop(rx);
            unsafe { CHILD_PIPE_FD = tx.into_raw_fd() };
            util::sigaction_simple(libc::SIGINT, libc::SIG_DFL)?;
            util::sigaction_simple(libc::SIGTSTP, on_child_sigtstp as *const () as usize)?;

            if let Err(err) = evaluator.eval(&ast) {
                eprintln!("{}", err);
            }

            util::sigaction_simple(libc::SIGTSTP, libc::SIG_IGN)?;
            unsafe {
                if CHILD_PIPE_FD >= 0 {
                    let mut tx = io::PipeWriter::from_raw_fd(CHILD_PIPE_FD);
                    tx.write_all(env::current_dir()?.as_os_str().as_bytes())?;
                }
            }
            return Ok(());
        }

        mem::drop(tx);
        let mut buf = Vec::new();
        if let Ok(_) = rx.read_to_end(&mut buf) {
            let dir = path::PathBuf::from(ffi::OsStr::from_bytes(&buf));
            if !dir.is_empty() && dir != working_dir {
                working_dir = dir;
                env::set_current_dir(&working_dir).ok();
                if let Ok(mut child) = process::Command::new("ls").spawn() {
                    child.wait()?;
                }
            }
        }

        let mut status = 0;
        unsafe { libc::waitpid(pid, &mut status, libc::WUNTRACED) };
    }
}
