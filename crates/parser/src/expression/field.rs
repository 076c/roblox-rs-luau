use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct Field {
    pub base: Box<Expression>,
    pub field: Box<Expression>,
}
