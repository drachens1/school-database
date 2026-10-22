use rustc_hash::FxHashMap;

use crate::{command::{expressions::table::ColumnTypeExpr, response_writers::response_writer::ResponseWriter}, tables::{column::Column, tier::{Tier, create_default_tiers}}};

pub struct Table {
    pub name: String,
    pub columns: FxHashMap<String, Column>,
    pub row_size: usize,
    pub fixed_data: Vec<u8>, 
    pub tiers: [Tier; 6]
}

impl Table {//Newcastle, Leicester, Sussex, York, Northumbria University
    pub fn new(name: &str, columns_type: Vec<ColumnTypeExpr>) -> Self {
        let mut row_size = 0;

        let columns: FxHashMap<String ,Column> = columns_type.iter()
            .map(|column_type| {
                let data_type = column_type.data_type.clone().to_data_type();
                let relative_offset = row_size.clone();
                let size = data_type.fixed_size();
                row_size += if size == 0 {
                    4
                } else {
                    size
                };
                let column_name = column_type.name.to_string();
                (column_name.clone(), Column {
                    name: column_name,
                    relative_offset,
                    data_type,
                })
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

    pub fn get_all_data_from_column(&self, column_name: &str, response_writer: &mut ResponseWriter) {

    }

    pub fn get_column(&self, column_name: &str) -> Option<&Column> {
        self.columns.get(column_name)
    }

    pub fn get_column_mut(&mut self, column_name: &str) -> Option<&mut Column> {
        self.columns.get_mut(column_name)
    }
}
