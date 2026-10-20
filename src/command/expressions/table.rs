use crate::data_types::data_type_enum::DataTypeEnum;

#[derive(Debug)]
pub struct TableExpr<'command> {
    pub name: &'command str,
    pub columns: Vec<ColumnTypeExpr<'command>>,
}

#[derive(Debug)]
pub struct ColumnTypeExpr<'command> {
    pub name: &'command str,
    pub data_type: DataTypeEnum<'command>,
    pub primary_key: bool,
    pub not_null: bool,
}
