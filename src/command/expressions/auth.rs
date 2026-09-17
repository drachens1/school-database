
#[derive(Debug)]
pub struct AuthExpr<'command> {
    pub password_expr: Option<PasswordExpr<'command>>,
    pub key_expr: Option<KeyExpr<'command>>
}

#[derive(Debug)]
pub struct PasswordExpr<'command> {
    pub name: &'command str,
    pub password: &'command str,
}

#[derive(Debug)]
pub struct KeyExpr<'command> {
    pub key: &'command str,
}

