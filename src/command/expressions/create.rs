
#[derive(Debug)]
pub struct CreateExpr<'command> {
    pub user_expr: Option<UserExpr<'command>>,
    pub database_expr: Option<DatabaseExpr<'command>>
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

