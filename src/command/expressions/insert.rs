
pub struct InsertExpr<'command> {
    pub table: &'command str,
    pub columns: Vec<&'command str>,
    pub values: Vec<InsertRow<'command>>,
}

pub struct InsertRow<'command> {
    pub data: Vec<&'command str>
}
