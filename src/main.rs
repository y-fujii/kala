mod editor;
mod eval;
mod lexer;
mod parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut evaluator = eval::Evaluator::new()?;
    let mut editor = editor::Editor::new();
    loop {
        let line = editor.readline()?;
        let Some(ast) = parser::parse(&line) else {
            eprintln!("Syntax error.");
            continue;
        };
        dbg!(&ast);
        if let Err(err) = evaluator.eval(&ast) {
            eprintln!("{}", err);
        }
    }
    //Ok(())
}
