use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct Closure {
    pub params: Vec<Expression>,
    pub body: Box<Expression>,
}
