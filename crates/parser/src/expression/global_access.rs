#[derive(Debug, PartialEq, Clone)]
pub struct GlobalAccess {
    pub global_name: String,
    pub mutable: bool,
}
