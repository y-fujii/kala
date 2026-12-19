use crate::*;
use std::{cmp, env, error, path, process};

pub struct Evaluator {
    cd_stack: Vec<path::PathBuf>, // cd_stack.len() >= 1.
    cd_index: usize,
}

impl Evaluator {
    pub fn new() -> Result<Evaluator, Box<dyn error::Error>> {
        let cwd = env::current_dir()?;
        Ok(Evaluator {
            cd_stack: vec![cwd],
            cd_index: 0,
        })
    }

    pub fn eval(&mut self, stmt: &parser::Statement) -> Result<(), Box<dyn error::Error>> {
        match stmt {
            parser::Statement::Command(cmd) => self.eval_command(cmd),
            parser::Statement::Empty => Ok(()),
        }
    }

    fn eval_command(&mut self, cmd: &[String]) -> Result<(), Box<dyn error::Error>> {
        // XXX: remove later.
        match cmd[0].as_str() {
            "cd" => {
                self.cd_stack.truncate(self.cd_index + 1);
                let cwd = env::current_dir()?;
                self.cd_stack.extend(cmd[1..].iter().map(|e| cwd.join(e)));
                self.cd_index = self.cd_stack.len() - 1;
                set_current_dir(&self.cd_stack[self.cd_index])?;
            }
            "pd" => {
                self.cd_index = cmp::max(self.cd_index, 1) - 1;
                set_current_dir(&self.cd_stack[self.cd_index])?;
            }
            "nd" => {
                self.cd_index = cmp::min(self.cd_index + 1, self.cd_stack.len() - 1);
                set_current_dir(&self.cd_stack[self.cd_index])?;
            }
            _ => {
                if let Ok(mut child) = process::Command::new(&cmd[0]).args(&cmd[1..]).spawn() {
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
