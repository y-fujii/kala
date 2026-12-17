mod editor;
mod eval;
mod lexer;
mod parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let mut editor = editor::Editor::new();
        let line = editor.readline()?;
        let Some(ast) = parser::parse(&line) else {
            eprintln!("Syntax error.");
            continue;
        };
        eval::eval(&ast).ok();
    }
    //Ok(())
}
