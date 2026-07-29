use parse_err::{Error, Expected, Found, ParseErr};
use span::Span;
use tokenizer::{Token, TokenKind};

use crate::{
    expression::{Expression, ExpressionType},
    function_call::FunctionCall,
    global_access::GlobalAccess,
    number::Number,
    path::Path,
    tuple::Tuple,
    unit::Unit,
};

mod expression;
mod function_call;
mod global_access;
mod number;
mod path;
mod tuple;
mod unit;
mod unknown;

/// The token parser
/// Parses tokens into nodes
pub struct Parser {
    /// The input tokens
    tokens: Vec<Token>,

    /// The current position
    cursor: usize,
}

impl Parser {
    /// Creates a new Parser
    pub fn new(tokens: Vec<Token>, cursor: usize) -> Self {
        Self { tokens, cursor }
    }

    /// Returns the current position
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn current_span(&self) -> Span {
        self.tokens
            .get(self.cursor)
            .map(|t| t.span.clone())
            .unwrap_or_else(|| {
                let pos = self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0);

                Span::new(pos, pos)
            })
    }

    pub fn previous_span(&self) -> Span {
        self.tokens
            .get(self.cursor.saturating_sub(1))
            .map(|t| t.span.clone())
            .unwrap_or_else(|| Span::new(0, 0))
    }

    /// Returns the current token
    pub fn current(&self) -> Result<&Token, ParseErr<TokenKind>> {
        self.tokens.get(self.cursor).ok_or_else(|| {
            let eof = self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0);

            ParseErr::new(
                eof,
                eof,
                Error::UnexpectedToken {
                    expected: vec![],
                    found: Found::Eof,
                },
            )
        })
    }

    /// Returns the current token
    pub fn current_mut(&mut self) -> Option<&mut Token> {
        self.tokens.get_mut(self.cursor)
    }

    /// Expects a kind of token
    pub fn expect(&mut self, token_kind: TokenKind) -> Result<&Token, ParseErr<TokenKind>> {
        let eof_pos = self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0);

        match self.consume() {
            Some(tok) if tok.token_kind == token_kind => Ok(tok),

            Some(tok) => Err(ParseErr::new(
                tok.span.start_pos,
                tok.span.end_pos,
                Error::UnexpectedToken {
                    expected: vec![Expected::Token(token_kind)],
                    found: Found::Token(tok.token_kind.clone()),
                },
            )),

            None => Err(ParseErr::new(
                eof_pos,
                eof_pos,
                Error::UnexpectedToken {
                    expected: vec![Expected::Token(token_kind)],
                    found: Found::Eof,
                },
            )),
        }
    }

    /// Expects an identifier, or errors back
    pub fn expect_identifier(&mut self) -> Result<&Token, ParseErr<TokenKind>> {
        let eof_pos = self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0);

        match self.consume() {
            Some(tok) => match &tok.token_kind {
                TokenKind::Identifier(_) => Ok(tok),
                _ => Err(ParseErr::new(
                    tok.span.start_pos,
                    tok.span.end_pos,
                    Error::UnexpectedToken {
                        expected: vec![Expected::Identifier],
                        found: Found::Token(tok.token_kind.clone()),
                    },
                )),
            },

            None => Err(ParseErr::new(
                eof_pos,
                eof_pos,
                Error::UnexpectedToken {
                    expected: vec![Expected::Identifier],
                    found: Found::Eof,
                },
            )),
        }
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

    /// Returns the last position
    pub fn cursor_position(&self) -> usize {
        self.tokens
            .get(self.cursor)
            .map(|t| t.span.start_pos)
            .unwrap_or_else(|| self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0))
    }

    /// Attempts to consume a token and converts into the `Result` type
    pub fn try_consume(&mut self) -> Result<&Token, ParseErr<TokenKind>> {
        let pos = self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0);

        self.consume().ok_or(ParseErr::new(
            pos,
            pos,
            Error::UnexpectedToken {
                expected: vec![Expected::Token(TokenKind::Delim(")".into()))],
                found: Found::Eof,
            },
        ))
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

        if let TokenKind::Delim(other_delim) = &token.token_kind
            && *other_delim == delim
        {
            return Some(token);
        }

        None
    }

    /// Shifts the cursor by `offset` amount
    /// Returns `Err` if the cursor is out of bounds
    pub fn shift_cursor(&mut self, offset: usize) -> Result<(), ()> {
        if self.cursor() + offset > self.tokens.len() {
            return Err(());
        }

        self.cursor += offset;

        Ok(())
    }

    /// Shifts the cursor by a negative `offset`
    /// Returns `Err` if the cursor is out of bounds
    pub fn displace_cursor(&mut self, offset: usize) -> Result<(), ()> {
        if self.cursor() + offset > self.tokens.len() {
            return Err(());
        }

        self.cursor -= offset;

        Ok(())
    }

    /// Parses an expression list stopping at a given delimiter
    /// `delim`: The delimiter to stop at
    pub fn parse_list_with_delim(
        &mut self,
        delim: String,
    ) -> Result<Vec<Expression>, ParseErr<TokenKind>> {
        let mut list = Vec::new();

        while !matches!(
            self.current().map(|t| &t.token_kind),
            Ok(TokenKind::Delim(d)) if d == &delim
        ) {
            list.push(self.parse_expression()?);

            if self.current()?.token_kind != TokenKind::Op(",".into()) {
                break;
            } else {
                self.try_consume()?;
            }
        }

        let _ = self.expect(TokenKind::Delim(delim))?;

        Ok(list)
    }

    /// Syntactically parses a function call of any kind
    /// We parse the callee and then recursively parse the argument list until the next token is not `(`
    /// ```rs
    /// let res = foo(bar);
    /// ```
    ///
    /// or
    ///
    /// ```rs
    /// let (foo, bar) = std::foo::bar(Vec::new());
    /// ```
    pub fn parse_function_call(&mut self) -> Result<Expression, ParseErr<TokenKind>> {
        let mut callee = self.parse_primary_expression()?;
        let mut last_pos = callee.span.start_pos;

        while self
            .current()
            .is_ok_and(|t| t.token_kind == TokenKind::Delim("(".into()))
        {
            let _ = self.try_consume()?;

            let argument_list = self.parse_list_with_delim(")".into())?;

            callee = Expression::new(
                ExpressionType::FunctionCall(FunctionCall {
                    callee: Box::new(callee),
                    arguments: argument_list.into_iter().map(|t| Box::new(t)).collect(),
                }),
                Span::new(last_pos, self.previous_span().end_pos),
            );

            last_pos = callee.span.start_pos;
        }

        Ok(callee)
    }

    /// Parses an expression of any type
    pub fn parse_expression(&mut self) -> Result<Expression, ParseErr<TokenKind>> {
        self.parse_function_call()
    }

    /// Parses a primary expression
    /// Primary expressions are expressions which do not involve other
    /// expressions | aren't dependent on other expressions to function
    pub fn parse_primary_expression(&mut self) -> Result<Expression, ParseErr<TokenKind>> {
        let token = self.try_consume()?.clone();

        match &token.token_kind.clone() {
            TokenKind::Delim(delim) => match delim.as_str() {
                "(" => {
                    // () form a Unit literal
                    if let TokenKind::Delim(d) = &self.current()?.token_kind
                        && d == ")"
                    {
                        let _ = self.try_consume()?;

                        return Ok(Expression::new(
                            ExpressionType::Unit(Unit { keyword: false }),
                            Span::new(token.span.start_pos, self.previous_span().end_pos),
                        ));
                    }

                    let start = token.span.start_pos;

                    let expressions = self.parse_list_with_delim(")".to_string())?;

                    Ok(Expression::new(
                        ExpressionType::Tuple(Tuple { expressions }),
                        Span::new(start, self.previous_span().end_pos),
                    ))
                }

                _ => {
                    let pos = self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0);

                    Err(ParseErr::new(
                        pos,
                        pos,
                        Error::UnexpectedToken {
                            expected: vec![Expected::Token(TokenKind::Delim(")".into()))],
                            found: Found::Eof,
                        },
                    ))
                }
            },

            TokenKind::Identifier(ident) => {
                let starting_pos = token.span.start_pos;
                let name = ident.clone();

                let mut path_indices: Vec<String> = vec![name.clone()];

                while self
                    .current()
                    .is_ok_and(|t| t.token_kind == TokenKind::Op(":".into()))
                    && self
                        .next()
                        .is_some_and(|t| t.token_kind == TokenKind::Op(":".into()))
                {
                    let _ = self.try_consume()?;
                    let _ = self.try_consume()?;

                    path_indices.push(match &self.expect_identifier()?.token_kind {
                        TokenKind::Identifier(i) => i.to_owned(),
                        _ => unreachable!(),
                    });
                }

                if path_indices.len() > 1 {
                    return Ok(Expression::new(
                        ExpressionType::Path(Path {
                            path_indices: path_indices,
                        }),
                        Span::new(starting_pos, self.previous_span().end_pos),
                    ));
                }

                Ok(Expression::new(
                    ExpressionType::GlobalAccess(GlobalAccess { global_name: name }),
                    Span::new(starting_pos, token.span.end_pos),
                ))
            }

            TokenKind::Number(num) => {
                let parsed = num.parse::<f64>().map_err(|_| {
                    ParseErr::new(
                        token.span.start_pos,
                        token.span.end_pos,
                        Error::NumberNotParseable,
                    )
                })?;

                Ok(Expression::new(
                    ExpressionType::Number(Number { number: parsed }),
                    Span::new(token.span.start_pos, token.span.end_pos),
                ))
            }

            _ => {
                let span = self.current_span();
                Err(ParseErr::new(
                    span.start_pos,
                    span.end_pos,
                    Error::UnexpectedToken {
                        expected: vec![Expected::Expression],
                        found: Found::Token(self.current()?.token_kind.clone()),
                    },
                ))
            }
        }
    }
}
