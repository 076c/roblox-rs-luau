/// An error struct containing necessary
/// information about where the code error
/// is located
#[derive(Debug, Clone, PartialEq)]
pub struct ParseErr {
    /// The starting column of the error
    starting_column: usize,

    /// The ending column of the error
    ending_column: usize,

    /// The error message
    message: String,
}

impl ParseErr {
    /// Creates a new `ParseErr` with a given message
    pub fn new(starting_column: usize, ending_column: usize, message: String) -> Self {
        Self {
            starting_column,
            ending_column,
            message,
        }
    }

    /// Creates a new `ParseErr` without any location
    pub fn without_locaton(message: String) -> Self {
        Self {
            starting_column: 0,
            ending_column: 0,
            message,
        }
    }

    /// Converts the `ParseErr` into `String`
    pub fn to_string(&self) -> String {
        format!(
            "err({},{}): {}",
            self.starting_column, self.ending_column, self.message
        )
    }
}
