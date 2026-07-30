use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct Return {
    pub expr: Expression,
    pub implicit: bool,
}
