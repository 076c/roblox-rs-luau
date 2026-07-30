use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct ExpressionStatement {
    pub expr: Expression,
}
