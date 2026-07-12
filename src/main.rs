fn main() -> Result<(), String> {
    let mut code = String::new();
    std::io::stdin()
        .read_line(&mut code)
        .map_err(|e| e.to_string())?;

    println!("{:?}", tokenizer::Tokenizer::tokenize_source(&code));

    Ok(())
}
