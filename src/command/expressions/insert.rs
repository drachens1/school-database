
#[derive(Debug)]
pub struct InsertExpr<'command> {
    pub table: &'command str,
    pub columns: Vec<&'command str>,
    pub values: Vec<&'command str>,
    pub width: usize,
}

