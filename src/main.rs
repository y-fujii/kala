mod editor;
mod eval;
mod lexer;
mod parser;
mod util;
use std::{error, ptr};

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

        let pid = util::check_syscall(unsafe { libc::fork() })?;
        if pid == 0 {
            if let Err(err) = evaluator.eval(&ast) {
                eprintln!("{}", err);
            }
            return Ok(());
        }

        let mut status = 0;
        unsafe { libc::waitpid(pid, &mut status, 0) };
    }
}
