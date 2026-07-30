/// Enum list containing every possible error
#[derive(Debug, Clone, PartialEq)]
pub enum Error<T> {
    UnexpectedToken {
        expected: Vec<Expected<T>>,
        found: Found<T>,
    },

    NumberNotParseable,
    CannotMutate,

    TokenizerExpectedCharacter(char),
    TokenizerUnexpectedCharacter(char),

    ParserUnexpecterCharacter(char),

    InvalidTokenIndex(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expected<T> {
    Identifier,
    Expression,
    UnOp,
    Token(T),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Found<T> {
    Token(T),
    Eof,
}

/// An error struct containing necessary
/// information about where the code error
/// is located
#[derive(Debug, Clone, PartialEq)]
pub struct ParseErr<T> {
    /// The starting column of the error
    starting_column: usize,

    /// The ending column of the error
    ending_column: usize,

    /// The error message
    error: Error<T>,
}

impl<T> ParseErr<T> {
    /// Creates a new `ParseErr` with a given message
    pub fn new(starting_column: usize, ending_column: usize, error: Error<T>) -> Self {
        Self {
            starting_column,
            ending_column,
            error,
        }
    }

    /// Creates a new `ParseErr` without any location
    pub fn without_locaton(error: Error<T>) -> Self {
        Self {
            starting_column: 0,
            ending_column: 0,
            error,
        }
    }

    // Getters
    pub fn start(&self) -> usize {
        self.starting_column
    }

    pub fn end(&self) -> usize {
        self.ending_column
    }

    pub fn error(&self) -> &Error<T> {
        &self.error
    }
}

fn format_expected<T: std::fmt::Display>(expected: &[Expected<T>]) -> String {
    expected
        .iter()
        .map(|e| match e {
            Expected::Identifier => "identifier".to_string(),
            Expected::Token(t) => format!("{}", t),
            Expected::Expression => "expression".into(),
            Expected::UnOp => "unary operator".into(),
        })
        .collect::<Vec<_>>()
        .join(" or ")
}

fn format_found<T: std::fmt::Display>(found: &Found<T>) -> String {
    match found {
        Found::Token(t) => format!("{}", t),
        Found::Eof => "end of file".into(),
    }
}

impl<T: std::fmt::Display> ParseErr<T> {
    pub fn display(&self, source: &str) -> String {
        let mut output = String::new();

        let mut pos = self.starting_column.min(source.len());

        while pos > 0
            && (source.as_bytes()[pos - 1] == b'\n' || source.as_bytes()[pos - 1] == b'\r')
        {
            pos -= 1;
        }

        let line_start = source[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);

        let line_end = source[line_start..]
            .find('\n')
            .map(|i| line_start + i)
            .unwrap_or(source.len());

        let line = &source[line_start..line_end];

        let column = pos - line_start;

        output.push_str("error: ");

        match &self.error {
            Error::UnexpectedToken { expected, found } => {
                output.push_str(&format!(
                    "expected {}, found {}",
                    format_expected(expected),
                    format_found(found)
                ));
            }

            Error::TokenizerExpectedCharacter(c) => {
                output.push_str(&format!("expected character '{}'", c));
            }

            Error::TokenizerUnexpectedCharacter(c) => {
                output.push_str(&format!("unexpected character '{}'", c));
            }

            Error::ParserUnexpecterCharacter(c) => {
                output.push_str(&format!("unexpected character '{}'", c));
            }

            Error::InvalidTokenIndex(i) => {
                output.push_str(&format!("invalid token index {}", i));
            }

            Error::CannotMutate => {
                output.push_str("cannot mutate expression");
            }

            Error::NumberNotParseable => output.push_str("number not parseable"),
        }

        output.push_str("\n\n");

        let underline_length = if self.ending_column > self.starting_column {
            self.ending_column - self.starting_column
        } else {
            1
        };

        output.push_str(&format!("1 | {}\n", line));

        output.push_str("  | ");

        for _ in 0..column {
            output.push(' ');
        }

        for _ in 0..underline_length {
            output.push('^');
        }

        output.push('\n');

        output.push_str("  | ");

        match &self.error {
            Error::UnexpectedToken { expected, found } => {
                output.push_str(&format!(
                    "expected {}, found {}",
                    format_expected(expected),
                    format_found(found)
                ));
            }

            _ => {}
        };

        output
    }
}
