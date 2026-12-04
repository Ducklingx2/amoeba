mod errors;
mod interpreter;
mod lexer;
mod parser;

use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: amoeba <file.ameba>");
        return;
    }

    if !args[1].ends_with(".ameba") {
        eprintln!("Amoeba files must use the .ameba extension.");
        return;
    }

    let source = match fs::read_to_string(&args[1]) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("Could not read file: {error}");
            return;
        }
    };

    let mut lexer = lexer::Lexer::new(&source);

    match lexer.tokenize() {
        Ok(tokens) => {
            let mut parser = parser::Parser::new(&tokens);

            match parser.parse() {
                Ok(statements) => {
                    let mut interpreter = interpreter::Interpreter::new();

                    if let Err(error) = interpreter.interpret(&statements) {
                        eprintln!("Runtime error: {error}");
                    }
                }

                Err(error) => {
                    eprintln!("{}", error.render(&args[1], &source));
                }
            }
        }

        Err(error) => {
            eprintln!("{}", error.render(&args[1], &source));
        }
    }
}
