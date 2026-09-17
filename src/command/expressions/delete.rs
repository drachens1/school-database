
#[derive(Debug)]
pub struct DeleteExpr<'command> {
    pub user_expr: Option<DUserExpr<'command>>,
}

#[derive(Debug)]
pub struct DUserExpr<'command> {
    pub name: &'command str,
}

