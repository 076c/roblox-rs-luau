use parse_err::{Error, ParseErr};
use span::Span;

/// The token enum
/// NOTE: We allocate a `String` for operators aswell because of floor division (//)
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Identifier: Any named keyword (which is alphanumeric with the inclusion of underscores)
    Identifier(String),

    Keyword(String),

    // String: A list of tokens compressed starting from the opening quote and ending at the ending quote
    String(String),

    // Number: A number of any kind
    Number(String),

    // Op: Any operator (for example +, -) with the exclusion of compound operators
    // such as +=, -=
    Op(String),

    // Delim: Delimiter of any type
    // such as (), {}, [] or <>
    Delim(String),

    // CompoundOp: Any compound operator (for example +=, -=)
    // Obsolete
    // CompoundOp(String),

    // Eq: The equal sign
    Eq,

    // EOF: End Of File
    EOF,

    // Unknown: Unknown
    Unknown,
}

const KEYWORDS: &[&str] = &["true", "false", "let", "mut"];

use std::fmt;

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Identifier(i) => write!(f, "'{}'", i),
            TokenKind::Keyword(kword) => write!(f, "'{}'", kword),
            TokenKind::EOF => write!(f, "end of file"),
            TokenKind::Eq => write!(f, "equals sign"),
            TokenKind::Number(n) => write!(f, "'{}'", n),
            TokenKind::String(s) => write!(f, "\"{}\"", s.escape_default()),
            TokenKind::Unknown => write!(f, "unknown"),
            TokenKind::Delim(delim) => write!(f, "'{}'", delim),
            TokenKind::Op(op) => write!(f, "'{}'", op),
        }
    }
}

/// The token struct
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// The span
    pub span: Span,

    /// The token kind
    pub token_kind: TokenKind,
}

impl Token {
    /// Create a token with location
    /// ```rs
    /// let str = Token::new(0, 10, TokenKind::String("Hello world"));
    ///
    /// Ok(str)
    /// ```
    pub fn new(starting_column: usize, ending_column: usize, token_kind: TokenKind) -> Self {
        Self {
            token_kind,
            span: Span::new(starting_column, ending_column),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokenizerResult {
    /// Output tokens tokenizer by the tokenizer
    pub output_tokens: Vec<Token>,
}

pub struct Tokenizer<'a> {
    /// Cursor positon in the stream
    cursor: usize,

    /// Characters
    chars: &'a [char],
}

impl<'a> Tokenizer<'a> {
    /// Takes a `String` and tokenizes it into tokens
    /// and returns a `TokenizerResult`
    /// ```rs
    /// let res = Tokenizer::tokenize_source(&"println!(\"Hello world!\");".into());
    ///
    /// Some(res)
    /// ```
    pub fn tokenize_source(input: &String) -> Result<TokenizerResult, ParseErr<TokenKind>> {
        let mut tokens = Vec::new();

        let chars = input.chars().collect::<Vec<char>>();

        let mut tokenizer = Tokenizer {
            cursor: 0,
            chars: chars.as_slice(),
        };

        while tokenizer.cursor < tokenizer.chars.len() {
            let parsed = tokenizer.parse_token()?;

            if let Some(token) = parsed {
                tokens.push(token);
            } else {
                // all tokens parsed
                // can break now
                break;
            }
        }

        // add EOF
        tokens.push(Token::new(
            tokenizer.cursor,
            tokenizer.cursor,
            TokenKind::EOF,
        ));

        Ok(TokenizerResult {
            output_tokens: tokens,
        })
    }

    /// Shifts the cursor by a given offset
    fn shift_cursor(&mut self, offset: usize) -> () {
        self.cursor += offset;
    }

    /// Displace the cursor back by a given offset
    fn displace_cursor(&mut self, offset: usize) -> () {
        self.cursor -= offset;
    }

    /// Reads a character from the stream and returns it while shifting the cursor by 1
    /// Returns `None` if the cursor exceeded EOF
    fn read_char(&mut self) -> Option<char> {
        let char = self.chars.get(self.cursor)?;

        // Increment the cursor by 1
        self.shift_cursor(1);

        Some(*char)
    }

    /// Returns the current character without incrementing
    /// the cursor
    fn char(&self) -> Option<&char> {
        self.chars.get(self.cursor)
    }

    /// Reads a word until the first non-alphanumeric character is encountered
    /// Always returns String
    fn read_word(&mut self) -> String {
        let mut word = String::new();

        while self
            .char()
            .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
        {
            word.push(self.read_char().unwrap());
        }

        word
    }

    /// Reads a number until a non-number is encountered
    fn read_number(&mut self) -> String {
        let mut number = String::new();

        // allow _ for seperators, derived from Luau
        // delimiters don't get transpiled in the source
        while self.char().is_some_and(|c| c.is_ascii_digit() || *c == '_') {
            number.push(self.read_char().unwrap());
        }

        number
    }

    /// Reads a string until the closing quote is found
    /// We don't have to shift the cursor back for this
    fn read_string(&mut self, closing_quote: char) -> Result<String, ParseErr<TokenKind>> {
        let starting_pos = self.cursor;
        let mut str = String::new();

        // TODO: allow escapes, add later
        while self.char().is_some_and(|c| *c != closing_quote) {
            str.push(self.read_char().unwrap());

            if self.char().is_none() {
                return Err(ParseErr::new(
                    starting_pos,
                    self.cursor,
                    Error::TokenizerExpectedCharacter(closing_quote),
                ));
            } else if *self.char().unwrap() == '\n' {
                return Err(ParseErr::new(
                    starting_pos,
                    self.cursor,
                    Error::TokenizerUnexpectedCharacter('\n'),
                ));
            }
        }

        // consume the closing quote
        self.shift_cursor(1);

        Ok(str)
    }

    /// Parses a token and returns a `Token`
    fn parse_token(&mut self) -> Result<Option<Token>, ParseErr<TokenKind>> {
        if self.char().is_none() {
            return Ok(None);
        }

        let char = self.read_char().unwrap();

        // for operations like these, we have to shift
        // the cursor back by 1 to retain the original
        // string
        if char.is_ascii_alphabetic() || char == '_' {
            self.displace_cursor(1);

            let starting_pos = self.cursor;
            let word = self.read_word();
            let kind = match KEYWORDS.iter().any(|k| *k == word) {
                true => TokenKind::Keyword(word),
                false => TokenKind::Identifier(word),
            };

            return Ok(Some(Token::new(starting_pos, self.cursor, kind)));
        } else if char.is_ascii_digit() {
            self.displace_cursor(1);

            let starting_pos = self.cursor;
            let kind = TokenKind::Number(self.read_number());

            return Ok(Some(Token::new(starting_pos, self.cursor, kind)));
        } else if char.is_whitespace() {
            // parse the next token
            // so we avoid returning None when we expect Some
            // in order to keep runtime clean

            return self.parse_token();
        }

        match char {
            '+' | '-' | '*' | '%' | '^' | '!' | '@' | '#' | '$' | ';' | ':' | '\\' | '?' | ','
            | '.' | '|' | '&' | '/' => Ok(Some(Token::new(
                self.cursor - 1,
                self.cursor,
                TokenKind::Op(char.into()),
            ))),

            '"' => {
                let starting_pos = self.cursor;
                let kind = TokenKind::String(self.read_string('"')?);

                Ok(Some(Token::new(starting_pos, self.cursor, kind)))
            }

            '=' => Ok(Some(Token::new(
                self.cursor - 1,
                self.cursor,
                TokenKind::Eq,
            ))),

            '[' | ']' | '(' | ')' | '<' | '>' | '{' | '}' => Ok(Some(Token::new(
                self.cursor - 1,
                self.cursor,
                TokenKind::Delim(char.into()),
            ))),

            _ => Ok(Some(Token::new(
                self.cursor - 1,
                self.cursor,
                TokenKind::Unknown,
            ))),
        }
    }
}
