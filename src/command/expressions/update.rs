
#[derive(Debug)]
pub struct UpdateExpr<'command> {
    pub table: &'command str,
    pub updates: Vec<(&'command str, &'command str)>
}
