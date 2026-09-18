use crate::command::expressions::create::DatabaseExpr;

#[derive(Debug)]
pub struct DropExpr<'command> {
    pub database_expr: Option<DatabaseExpr<'command>>
}
