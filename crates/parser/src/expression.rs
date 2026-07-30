use span::Span;

use crate::{
    array::Array, block::Block, bool::Bool, closure::Closure, field::Field,
    function_call::FunctionCall, global_access::GlobalAccess, method_call::MethodCall,
    number::Number, path::Path, string::StringLiteral, tuple::Tuple, unary::Unary, unit::Unit,
    unknown::Unknown,
};

#[derive(Debug, PartialEq, Clone)]
pub enum ExpressionType {
    Unit(Unit),
    Tuple(Tuple),
    Path(Path),
    GlobalAccess(GlobalAccess),
    FunctionCall(FunctionCall),
    Closure(Closure),
    Unary(Unary),
    Number(Number),
    Bool(Bool),
    Array(Array),
    Block(Block),
    Field(Field),
    MethodCall(MethodCall),
    StringLiteral(StringLiteral),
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
