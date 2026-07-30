use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub enum UnOp {
    Neg,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Unary {
    pub op: UnOp,
    pub expr: Box<Expression>,
}
