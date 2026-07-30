use span::Span;

use crate::statement::{expression_statement::ExpressionStatement, r#let::Let, r#return::Return};

pub mod expression_statement;
pub mod r#let;
pub mod r#return;

#[derive(Debug, PartialEq, Clone)]
pub enum StatementType {
    Let(Let),
    Return(Return),
    ExpressionStatement(ExpressionStatement),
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
