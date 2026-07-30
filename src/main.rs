fn main() -> Result<(), String> {
    let mut code = String::new();

    std::io::stdin()
        .read_line(&mut code)
        .map_err(|e| e.to_string())?;

    let tokens = tokenizer::Tokenizer::tokenize_source(&code).map_err(|e| e.display(&code))?;

    let mut parser = parser::Parser::new(tokens.output_tokens, 0);

    match parser.parse_let_assignment() {
        Ok(expr) => {
            println!("{:#?}", expr);
        }

        Err(err) => {
            println!("{}", err.display(&code));
        }
    }

    Ok(())
}
