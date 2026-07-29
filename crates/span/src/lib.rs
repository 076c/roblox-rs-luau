/// `Span` holds useful information on where a token / node
/// is located within the source. Used for error diagnosis and
/// linting.
#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub start_pos: usize,
    pub end_pos: usize,
}

impl Span {
    pub fn new(start_pos: usize, end_pos: usize) -> Self {
        Self { start_pos, end_pos }
    }
}
