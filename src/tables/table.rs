use rustc_hash::FxHashMap;

use crate::{command::{expressions::table::ColumnTypeExpr}, tables::{column::Column, tier::{Tier, create_default_tiers}}};

pub struct Table {
    pub name: String,
    pub column_names: FxHashMap<String, usize>,
    pub columns: Vec<Column>,
    pub row_size: usize,
    pub fixed_data: Vec<u8>, 
    pub row_num: usize,
    pub tiers: [Tier; 6]
}

impl Table {
    pub fn new(name: &str, columns_type: Vec<ColumnTypeExpr>) -> Self {
        let mut row_size = 0;

        let columns: Vec<Column> = columns_type.iter()
            .map(|column_type| {
                let data_type = column_type.data_type.clone();
                let relative_offset = row_size;
                let mut relative_end = relative_offset;
                let size = data_type.fixed_size();
                row_size += if size == 0 {
                    relative_end+=4;
                    4
                } else {
                    relative_end+=size;
                    size
                };
                let column_name = column_type.name.to_string();
                Column {
                    name: column_name,
                    relative_offset,
                    relative_end,
                    data_type,
                }
            })
            .collect();

        let mut column_names = FxHashMap::default();
        for (i, column) in columns.iter().enumerate() {
            column_names.insert(column.name.clone(), i);
        }

        Self {
            name: name.to_string(),
            columns,
            column_names,
            row_size,
            fixed_data: vec![],
            tiers: create_default_tiers(),
            row_num: 0,
        }
    }

    pub fn get_all_data_from_column(&self, column_name: &str) -> Vec<&str> {
        if let Some(column) = self.get_column(column_name) {
            let mut resp = Vec::with_capacity(self.row_size);
            for row in 0..self.row_num {
                let row_start = row * self.row_size;
                resp.push(
                    unsafe{str::from_utf8_unchecked(&self.fixed_data[row_start+column.relative_offset..row_start+column.relative_end])}
                );
            }
            resp
        } else {
            vec![]
        }
    }

    pub fn get_column(&self, column_name: &str) -> Option<&Column> {
        if let Some(i) = self.column_names.get(column_name) && let Some(column) = self.columns.get(*i) {
            Some(column)
        } else {
            None
        }
    }

    pub fn get_column_mut(&mut self, column_name: &str) -> Option<&mut Column> {
        if let Some(i) = self.column_names.get(column_name) && let Some(column) = self.columns.get_mut(*i) {
            Some(column)
        } else {
            None
        }
    }

    pub fn insert_row(&mut self, row: &[&str]) {
        for data in row {
            
        }
    }
}
