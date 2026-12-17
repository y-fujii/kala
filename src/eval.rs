use crate::*;

pub fn eval(stmt: &parser::Statement) -> Result<(), Box<dyn std::error::Error>> {
    match stmt {
        parser::Statement::Command(cmd) => {
            if let Ok(mut child) = std::process::Command::new(&cmd[0]).args(&cmd[1..]).spawn() {
                child.wait()?;
            }
        }
        parser::Statement::Empty => (),
    }
    Ok(())
}
