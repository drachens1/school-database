use crate::command::expressions::delete::DUserExpr;

#[derive(Debug)]
pub struct DisableExpr<'command> {
    pub user_expr: Option<DUserExpr<'command>>,
}
