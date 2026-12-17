use rustc_hash::FxHashMap;

use crate::tables::table::Table;

pub struct Database {
    pub name: String,

    pub table_names: FxHashMap<String, Table>,
}

impl Database {
    pub fn get_table_mut(&mut self, table_name: &str) -> Option<&mut Table> {
        self.table_names.get_mut(table_name)
    }

    
    pub fn get_table(&mut self, table_name: &str) -> Option<&Table> {
        self.table_names.get(table_name)
    } 

    pub fn tables(&self) -> Vec<&Table> {
        self.table_names.values().collect()
    }
}
