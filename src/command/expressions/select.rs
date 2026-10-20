
#[derive(Debug)]
pub struct SelectExpr<'command> {
    columns_return_expr: ColumnsReturnExpr<'command>,
    table: &'command str,
}

#[derive(Debug)]
pub struct ColumnsReturnExpr<'command> {
    columns: Vec<&'command str>
}


