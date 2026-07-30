use span::Span;

use crate::r#let::Let;

#[derive(Debug, PartialEq, Clone)]
pub enum StatementType {
    Let(Let),
}

#[derive(Debug, PartialEq, Clone)]
pub struct Statement {
    pub statement_type: StatementType,
    pub span: Span,
}

impl Statement {
    pub fn new(statement_type: StatementType, span: Span) -> Self {
        Self {
            statement_type,
            span,
        }
    }
}
