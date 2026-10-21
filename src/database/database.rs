use rustc_hash::FxHashMap;

use crate::tables::table::Table;

pub struct Database {
    pub name: String,

    pub table_names: FxHashMap<String, Table>,
}
