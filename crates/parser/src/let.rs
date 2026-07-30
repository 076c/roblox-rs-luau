use crate::expression::Expression;

#[derive(Debug, PartialEq, Clone)]
pub struct Let {
    pub left: Expression,
    pub right: Expression,
}
