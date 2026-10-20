use rustc_hash::FxHashMap;
use crate::tables::row::Table;

pub struct Database {
    pub name: String,

    pub table_names: FxHashMap<String, Table>,
}
