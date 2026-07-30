use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct MethodCall {
    pub method: Box<Expression>,
    pub callee: Box<Expression>,
    pub arguments: Vec<Expression>,
}
