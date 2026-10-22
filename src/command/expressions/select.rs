
#[derive(Debug)]
pub struct SelectExpr<'command> {
    pub columns_return_expr: ColumnsReturnExpr<'command>,
    pub table: &'command str,
}

#[derive(Debug)]
pub struct ColumnsReturnExpr<'command> {
    pub columns: Option<Vec<&'command str>>
}


