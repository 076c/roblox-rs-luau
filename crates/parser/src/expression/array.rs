use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct Array {
    pub elements: Vec<Expression>,
}
