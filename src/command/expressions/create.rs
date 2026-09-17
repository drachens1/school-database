
#[derive(Debug)]
pub struct CreateExpr<'command> {
    pub user_expr: Option<UserExpr<'command>>,
}

#[derive(Debug)]
pub struct UserExpr<'command> {
    pub name: &'command str,
    pub password: &'command str,
}

