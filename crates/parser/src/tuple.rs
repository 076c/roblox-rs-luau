use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct Tuple {
    pub expressions: Vec<Expression>,
}
