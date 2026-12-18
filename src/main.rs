mod editor;
mod eval;
mod lexer;
mod parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut evaluator = eval::Evaluator::new()?;
    loop {
        let mut editor = editor::Editor::new();
        let line = editor.readline()?;
        let Some(ast) = parser::parse(&line) else {
            eprintln!("Syntax error.");
            continue;
        };
        dbg!(&ast);
        evaluator.eval(&ast).ok();
    }
    //Ok(())
}
