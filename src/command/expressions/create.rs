use crate::command::expressions::table::TableExpr;


#[derive(Debug)]
pub struct CreateExpr<'command> {
    pub user_expr: Option<UserExpr<'command>>,
    pub database_expr: Option<DatabaseExpr<'command>>,
    pub table_expr: Option<TableExpr<'command>>,
}

#[derive(Debug)]
pub struct UserExpr<'command> {
    pub name: &'command str,
    pub password: &'command str,
}

#[derive(Debug)]
pub struct DatabaseExpr<'command> {
    pub name: &'command str,
}

