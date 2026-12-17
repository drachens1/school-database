use rustc_hash::{FxHashMap, FxHashSet};
use crate::{command::expressions::{insert::InsertExpr, table::ColumnTypeExpr}, tables::{column::Column, table_helpers::TablePointer, tier::{Tier, create_default_tiers}}};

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

    pub fn get_variable_data(&self, tier: u32, offset: u32) -> &[u8] {
        let tier = &self.tiers[tier as usize];
        let usize_offset = offset as usize;
        &tier.data[tier.data_size*usize_offset..tier.data_size*usize_offset+1]
    }

    pub fn insert_rows(&mut self, insert_expr: &InsertExpr<'_>) {
        let len = insert_expr.columns.len();
        let rows = insert_expr.values.len() / insert_expr.width;
        if insert_expr.columns.is_empty() {
            let mut table = FxHashSet::default();
            for column in insert_expr.columns.iter() {
                table.insert(self.column_names.get(*column).unwrap());
            }
            for row in 0..rows {
                let data = &insert_expr.values[len*row..(len+1)*row];
                let mut new_row = Vec::new();
                for (i, column) in self.columns.iter().enumerate() {
                    if !table.contains(&i) {
                        if column.data_type.fixed_size() == 0{
                            new_row.extend_from_slice(&[0,0,0,0]);
                        } else {
                            new_row.extend(&vec![0; column.data_type.fixed_size()]);
                        }
                        continue;
                    }
                    let mut out_bytes = vec![];
                    column.data_type.parse_from(data[i], &mut out_bytes).unwrap();
                    
                    if column.data_type.fixed_size() == 0 {
                        for tier in self.tiers.iter_mut() {
                            if out_bytes.len() < tier.data_size {
                                out_bytes.resize(tier.data_size, 0);
                                new_row.extend(TablePointer::new(i as u32, (tier.data.len() / tier.data_size) as u32 ).to_u8());
                                tier.data.extend(out_bytes);
                                break;
                            }
                        }
                    } else {
                        new_row.extend(out_bytes);
                    }
                }

                self.fixed_data.extend(new_row);
            }
        }
    }
}
