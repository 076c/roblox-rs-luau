use span::Span;

use crate::{
    expression::array::Array, expression::block::Block, expression::bool::Bool,
    expression::closure::Closure, expression::field::Field,
    expression::function_call::FunctionCall, expression::global_access::GlobalAccess,
    expression::method_call::MethodCall, expression::number::Number, expression::path::Path,
    expression::string::StringLiteral, expression::tuple::Tuple, expression::unary::Unary,
    expression::unit::Unit, expression::unknown::Unknown,
};

pub mod array;
pub mod block;
pub mod bool;
pub mod closure;
pub mod field;
pub mod function_call;
pub mod global_access;
pub mod method_call;
pub mod number;
pub mod path;
pub mod string;
pub mod tuple;
pub mod unary;
pub mod unit;
pub mod unknown;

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
