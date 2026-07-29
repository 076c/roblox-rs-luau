use span::Span;

use crate::{
    function_call::FunctionCall, global_access::GlobalAccess, number::Number, path::Path,
    tuple::Tuple, unit::Unit, unknown::Unknown,
};

#[derive(Debug, PartialEq, Clone)]
pub enum ExpressionType {
    Unit(Unit),
    Tuple(Tuple),
    Path(Path),
    GlobalAccess(GlobalAccess),
    FunctionCall(FunctionCall),
    Number(Number),
    Unknown(Unknown),
}

#[derive(Debug, PartialEq, Clone)]
pub struct Expression {
    pub expr: ExpressionType,
    pub span: Span,
}

impl Expression {
    pub fn new(expr: ExpressionType, span: Span) -> Self {
        Self { expr, span }
    }
}
