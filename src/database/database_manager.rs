use std::collections::HashMap;

use crate::database::database::Database;

#[derive(Default)]
pub struct DatabaseManager {
    databases: HashMap<String, Database>,
}

impl DatabaseManager {
    pub fn add_database(&mut self, database: Database) {
        self.databases.insert(database.name.clone(), database);
    }

    pub fn remove_database(&mut self, database_name: &str) -> bool {
        self.databases.remove(database_name).is_some()
    }
}

