use crate::command::expressions::where_::WhereExpr;

#[derive(Debug)]
pub struct UpdateExpr<'command> {
    pub table: &'command str,
    pub updates: Vec<(&'command str, &'command str)>,
    pub where_expr: WhereExpr<'command>,
}
