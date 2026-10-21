use crate::{command::expressions::table::ColumnTypeExpr, tables::{column::Column, tier::{Tier, create_default_tiers}}};

pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    pub row_size: usize,
    pub fixed_data: Vec<u8>, 
    pub tiers: [Tier; 6]
}

impl Table {
    pub fn new(name: &str, columns_type: Vec<ColumnTypeExpr>) -> Self {
        let mut row_size = 0;
        let columns: Vec<Column> = columns_type.iter()
            .map(|column_type| {
                let data_type = column_type.data_type.clone().to_data_type();
                let relative_offset = row_size.clone();
                let size = data_type.fixed_size();
                row_size += if size == 0 {
                    4
                } else {
                    size
                };
                Column {
                    name: column_type.name.to_string(),
                    relative_offset: relative_offset,
                    data_type,
                }
            })
            .collect();

        Self {
            name: name.to_string(),
            columns,
            row_size,
            fixed_data: vec![],
            tiers: create_default_tiers()
        }
    }
}
