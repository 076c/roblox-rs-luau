use tokenizer::{Token, TokenKind};

/// The token parser
/// Parses tokens into nodes
pub struct Parser {
    /// The input tokens
    tokens: Vec<Token>,

    /// The current position
    cursor: usize,
}

impl Parser {
    /// Returns the current position
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns the current token
    pub fn current(&self) -> Option<&Token> {
        self.tokens.get(self.cursor)
    }

    /// Returns the current token
    pub fn current_mut(&mut self) -> Option<&mut Token> {
        self.tokens.get_mut(self.cursor)
    }

    /// Returns the next token
    pub fn next(&self) -> Option<&Token> {
        self.tokens.get(self.cursor + 1)
    }

    /// Returns the next token
    pub fn next_mut(&mut self) -> Option<&mut Token> {
        self.tokens.get_mut(self.cursor + 1)
    }

    /// Consumes a token while returning it
    /// returns `None` if the cursor is outside of the
    /// stream
    pub fn consume(&mut self) -> Option<&Token> {
        if self.cursor >= self.tokens.len() {
            return None;
        }

        self.tokens.get(self.cursor).and_then(|e| {
            self.cursor += 1;

            Some(e)
        })
    }

    /// Returns `Some(tok)` if the current token is Eq, otherwise returns
    /// `None`
    pub fn eq(&mut self) -> Option<&Token> {
        let token = self.consume()?;

        if matches!(token.token_kind, TokenKind::Eq) {
            return Some(token);
        }

        None
    }

    /// Returns `Some(tok)` if the current token is Op(..), otherwise
    /// returns `None`
    pub fn op(&mut self, op: String) -> Option<&Token> {
        let token = self.consume()?;

        if let TokenKind::Op(o) = &token.token_kind
            && *o == op
        {
            return Some(token);
        }

        None
    }

    /// Returns `Some(tok)` if the current token is Delim(..), otherwise
    /// returns `None`
    pub fn delim(&mut self, delim: String) -> Option<&Token> {
        let token = self.consume()?;

        if let TokenKind::Op(other_delim) = &token.token_kind
            && *other_delim == delim
        {
            return Some(token);
        }

        None
    }

    pub fn parse_primary_expression(&mut self) {}
}
