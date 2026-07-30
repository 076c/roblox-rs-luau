use parse_err::{Error, Expected, Found, ParseErr};
use span::Span;
use tokenizer::{Token, TokenKind};

use crate::{
    expression::{
        Expression, ExpressionType,
        array::Array,
        block::Block,
        bool::Bool,
        closure::Closure,
        field::Field,
        function_call::FunctionCall,
        global_access::GlobalAccess,
        method_call::MethodCall,
        number::Number,
        path::Path,
        string::StringLiteral,
        tuple::Tuple,
        unary::{UnOp, Unary},
        unit::Unit,
    },
    statement::{
        Statement, StatementType, expression_statement::ExpressionStatement, r#let::Let,
        r#return::Return,
    },
};

mod expression;
mod statement;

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
    pub fn try_consume(
        &mut self,
        expected: Expected<TokenKind>,
    ) -> Result<&Token, ParseErr<TokenKind>> {
        let pos = self.tokens.last().map(|t| t.span.end_pos).unwrap_or(0);

        self.consume().ok_or(ParseErr::new(
            pos,
            pos,
            Error::UnexpectedToken {
                expected: vec![expected],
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

    /// Parses a `{}` body with statements
    /// ```
    /// let process_instance = |a| {
    ///     println(a);
    /// };
    /// ```
    ///
    /// ```
    /// while true {
    ///     println("running once");
    ///     break;
    /// }
    /// ```
    pub fn parse_statement_body(&mut self) -> Result<Block, ParseErr<TokenKind>> {
        let _ = self.expect(TokenKind::Delim("{".into()))?;
        let mut statements = Vec::new();

        while self.current()?.token_kind != TokenKind::Delim("}".into()) {
            self.parse_statement()?
                .and_then(|stmt| Some(statements.push(stmt)));
        }

        let _ = self.expect(TokenKind::Delim("}".into()))?;

        Ok(Block {
            statements: statements,
        })
    }

    /// Parses an expression list stopping at a given delimiter
    /// `delim`: The delimiter to stop at
    pub fn parse_list_with_delim(
        &mut self,
        delim: TokenKind,
        allow_ident_tag_parsing: bool,
    ) -> Result<Vec<Expression>, ParseErr<TokenKind>> {
        let mut list = Vec::new();

        while !matches!(
            self.current().map(|t| &t.token_kind),
            Ok(t) if t == &delim
        ) {
            list.push(self.parse_expression(allow_ident_tag_parsing)?);

            if self.current()?.token_kind != TokenKind::Op(",".into()) {
                break;
            } else {
                self.try_consume(Expected::Token(TokenKind::Op(",".into())))?;
            }
        }

        let _ = self.expect(delim)?;

        Ok(list)
    }

    /// Converts a `Token` into a unary operator
    /// returns `Option<UnOp>`
    pub fn token_to_unop(token_kind: &TokenKind) -> Option<UnOp> {
        match token_kind {
            TokenKind::Op(op) => match op.as_str() {
                "-" => Some(UnOp::Neg),
                _ => None,
            },

            _ => None,
        }
    }

    /// Parses a unary expression without any unary precedence
    /// ```
    /// // Negated value
    /// let negated = -10;
    ///
    /// let borrow = &foo;
    /// ```
    pub fn parse_unary_expression(
        &mut self,
        allow_ident_tag_parsing: bool,
    ) -> Result<Expression, ParseErr<TokenKind>> {
        if self
            .current()
            .is_ok_and(|tok| Self::token_to_unop(&tok.token_kind).is_some())
        {
            let op = self.try_consume(Expected::UnOp)?.clone();
            let expr = self.parse_field_access_dot(allow_ident_tag_parsing)?;

            let end_pos = expr.span.end_pos;

            return Ok(Expression::new(
                ExpressionType::Unary(Unary {
                    expr: Box::new(expr),
                    op: Self::token_to_unop(&op.token_kind).unwrap(),
                }),
                Span::new(op.span.start_pos, end_pos),
            ));
        }

        Ok(self.parse_field_access_dot(allow_ident_tag_parsing)?)
    }

    /// Syntactically parses a function call of any kind
    /// We parse the callee and then recursively parse the argument list until the next token is not `(`
    /// ```
    /// let res = foo(bar);
    /// ```
    ///
    /// or
    ///
    /// ```
    /// let (foo, bar) = std::foo::bar(Vec::new());
    /// ```
    pub fn parse_function_call(
        &mut self,
        allow_ident_tag_parsing: bool,
    ) -> Result<Expression, ParseErr<TokenKind>> {
        let mut callee = self.parse_primary_expression(allow_ident_tag_parsing, false)?;
        let mut last_pos = callee.span.start_pos;

        while self
            .current()
            .is_ok_and(|t| t.token_kind == TokenKind::Delim("(".into()))
        {
            let _ = self.try_consume(Expected::Token(TokenKind::Delim("(".into())))?;

            let argument_list =
                self.parse_list_with_delim(TokenKind::Delim(")".into()), allow_ident_tag_parsing)?;

            callee = Expression::new(
                ExpressionType::FunctionCall(FunctionCall {
                    callee: Box::new(callee),
                    arguments: argument_list,
                }),
                Span::new(last_pos, self.previous_span().end_pos),
            );

            last_pos = callee.span.start_pos;
        }

        Ok(callee)
    }

    /// Parses postfix expressions:
    /// ```
    /// Vec::new().iter();
    /// player.health;
    /// a.b.c();
    /// ```
    pub fn parse_field_access_dot(
        &mut self,
        allow_ident_tag_parsing: bool,
    ) -> Result<Expression, ParseErr<TokenKind>> {
        let mut base = self.parse_function_call(allow_ident_tag_parsing)?;

        let mut last_pos = base.span.start_pos;

        loop {
            match self.current() {
                Ok(t) if t.token_kind == TokenKind::Op(".".into()) => {
                    self.try_consume(Expected::Token(TokenKind::Op(".".into())))?;

                    let field = self.parse_primary_expression(allow_ident_tag_parsing, false)?;

                    if self
                        .current()
                        .is_ok_and(|t| t.token_kind == TokenKind::Delim("(".into()))
                    {
                        self.try_consume(Expected::Token(TokenKind::Delim("(".into())))?;

                        let argument_list = self.parse_list_with_delim(
                            TokenKind::Delim(")".into()),
                            allow_ident_tag_parsing,
                        )?;

                        base = Expression::new(
                            ExpressionType::MethodCall(MethodCall {
                                callee: Box::new(base),
                                method: Box::new(field),
                                arguments: argument_list,
                            }),
                            Span::new(last_pos, self.previous_span().end_pos),
                        );
                    } else {
                        base = Expression::new(
                            ExpressionType::Field(Field {
                                base: Box::new(base),
                                field: Box::new(field),
                            }),
                            Span::new(last_pos, self.previous_span().end_pos),
                        );
                    }

                    last_pos = base.span.start_pos;
                }

                Ok(t) if t.token_kind == TokenKind::Delim("(".into()) => {
                    self.try_consume(Expected::Token(TokenKind::Delim("(".into())))?;

                    let argument_list = self.parse_list_with_delim(
                        TokenKind::Delim(")".into()),
                        allow_ident_tag_parsing,
                    )?;

                    base = Expression::new(
                        ExpressionType::FunctionCall(FunctionCall {
                            callee: Box::new(base),
                            arguments: argument_list,
                        }),
                        Span::new(last_pos, self.previous_span().end_pos),
                    );

                    last_pos = base.span.start_pos;
                }

                _ => break,
            }
        }

        Ok(base)
    }

    /// Parses an expression of any type
    pub fn parse_expression(
        &mut self,
        allow_ident_tag_parsing: bool,
    ) -> Result<Expression, ParseErr<TokenKind>> {
        self.parse_unary_expression(allow_ident_tag_parsing)
    }

    /// Parses a primary expression
    /// Primary expressions are expressions which do not involve other
    /// expressions | aren't dependent on other expressions to function
    pub fn parse_primary_expression(
        &mut self,
        allow_ident_tag_parsing: bool,
        mutable: bool,
    ) -> Result<Expression, ParseErr<TokenKind>> {
        let token = self.try_consume(Expected::Expression)?.clone();

        match &token.token_kind.clone() {
            TokenKind::Delim(delim) => match delim.as_str() {
                "(" => {
                    // () form a Unit literal
                    if let TokenKind::Delim(d) = &self.current()?.token_kind
                        && d == ")"
                    {
                        let _ = self.try_consume(Expected::Token(TokenKind::Delim(")".into())))?;

                        return Ok(Expression::new(
                            ExpressionType::Unit(Unit { keyword: false }),
                            Span::new(token.span.start_pos, self.previous_span().end_pos),
                        ));
                    }

                    let start = token.span.start_pos;

                    let expressions = self.parse_list_with_delim(
                        TokenKind::Delim(")".to_string()),
                        allow_ident_tag_parsing,
                    )?;

                    Ok(Expression::new(
                        ExpressionType::Tuple(Tuple { expressions }),
                        Span::new(start, self.previous_span().end_pos),
                    ))
                }

                "{" => {
                    self.cursor -= 1;

                    Ok(Expression::new(
                        ExpressionType::Block(self.parse_statement_body()?),
                        Span::new(token.span.start_pos, self.previous_span().end_pos),
                    ))
                }

                "[" => Ok(Expression::new(
                    ExpressionType::Array(Array {
                        elements: self.parse_list_with_delim(
                            TokenKind::Delim("]".into()),
                            allow_ident_tag_parsing,
                        )?,
                    }),
                    Span::new(token.span.start_pos, self.previous_span().end_pos),
                )),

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
                    let _ = self.try_consume(Expected::Token(TokenKind::Op(":".into())))?;
                    let _ = self.try_consume(Expected::Token(TokenKind::Op(":".into())))?;

                    path_indices.push(match &self.expect_identifier()?.token_kind {
                        TokenKind::Identifier(i) => i.to_owned(),
                        _ => unreachable!(),
                    });
                }

                if path_indices.len() > 1 {
                    return Ok(Expression::new(
                        ExpressionType::Path(Path {
                            path_indices: path_indices,
                            mutable: mutable,
                        }),
                        Span::new(starting_pos, self.previous_span().end_pos),
                    ));
                }

                Ok(Expression::new(
                    ExpressionType::GlobalAccess(GlobalAccess {
                        global_name: name,
                        mutable: mutable,
                    }),
                    Span::new(starting_pos, token.span.end_pos),
                ))
            }

            TokenKind::Keyword(k) => {
                if *k == "true".to_string() || *k == "false".to_string() {
                    return Ok(Expression::new(
                        ExpressionType::Bool(Bool {
                            bool: if *k == "true" { true } else { false },
                        }),
                        Span::new(token.span.start_pos, token.span.end_pos),
                    ));
                } else if *k == "mut".to_string() {
                    if !allow_ident_tag_parsing {
                        let start_span = self.previous_span();
                        return Err(ParseErr::new(
                            start_span.start_pos,
                            self.current_span().end_pos,
                            Error::CannotMutate,
                        ));
                    }

                    return self.parse_primary_expression(allow_ident_tag_parsing, true);
                }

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

            TokenKind::String(str) => Ok(Expression::new(
                ExpressionType::StringLiteral(StringLiteral {
                    string: str.to_string(),
                }),
                Span::new(token.span.start_pos, token.span.end_pos),
            )),

            TokenKind::Op(op) => match op.as_str() {
                "|" => {
                    let start_pos = self.previous_span().start_pos;

                    let params =
                        self.parse_list_with_delim(TokenKind::Op("|".to_string()), true)?;
                    let body = self.parse_expression(false)?;

                    Ok(Expression::new(
                        ExpressionType::Closure(Closure {
                            params: params,
                            body: Box::new(body),
                        }),
                        Span::new(start_pos, self.previous_span().end_pos),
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
            },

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

    /// Parses a trailing return
    /// A trailing return (or an implicit return) is any return
    /// that trails a body and exits the function
    /// Has a change the return `ExpressionStatement` if the expression
    /// ends with a trailing `;`
    /// ```
    /// // trailing return
    /// [1, 2, 3].iter().map(|e| e + 2).collect()
    /// ```
    /// ```
    /// // expression statement
    /// [1, 2, 3].iter().map(|e| e + 2).collect();
    /// ```
    pub fn parse_implicit_return(&mut self) -> Result<Statement, ParseErr<TokenKind>> {
        let start_pos = self.current_span().start_pos;
        let expr = self.parse_expression(false)?;

        let trailing_semi = if let Ok(t) = self.current()
            && t.token_kind == TokenKind::Op(";".into())
        {
            true
        } else {
            false
        };

        if trailing_semi {
            return Ok(Statement::new(
                StatementType::ExpressionStatement(ExpressionStatement { expr: expr }),
                Span::new(start_pos, self.previous_span().end_pos),
            ));
        }

        Ok(Statement::new(
            StatementType::Return(Return {
                expr: expr,
                implicit: true,
            }),
            Span::new(start_pos, self.previous_span().end_pos),
        ))
    }

    /// Parses a `let` assignment
    /// ```
    /// // Tuple destructuring
    /// let (foo, bar) = (1, 2);
    ///
    /// // Single-hand assignment
    /// let foo = bar;
    /// ```
    pub fn parse_let_assignment(&mut self) -> Result<Statement, ParseErr<TokenKind>> {
        let _ = self.expect(TokenKind::Keyword("let".into()))?;

        let var = self.parse_expression(true)?;

        let _ = self.expect(TokenKind::Eq)?;

        let expr = self.parse_expression(false)?;

        let (start_pos, end_pos) = (var.span.start_pos, expr.span.end_pos);

        let _ = self.expect(TokenKind::Op(";".into()))?;

        Ok(Statement::new(
            StatementType::Let(Let {
                left: var,
                right: expr,
            }),
            Span::new(start_pos, end_pos),
        ))
    }

    /// Parses a statement any given type
    pub fn parse_statement(&mut self) -> Result<Option<Statement>, ParseErr<TokenKind>> {
        if self
            .current()
            .is_ok_and(|t| t.token_kind == TokenKind::Keyword("let".into()))
        {
            return self.parse_let_assignment().map(|s| Some(s));
        } else {
            return self.parse_implicit_return().map(|s| Some(s));
        }
    }
}
