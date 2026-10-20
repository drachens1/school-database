use rustc_hash::FxHashMap;
use crate::database::database::Database;

#[derive(Default)]
pub struct DatabaseManager {
    databases: FxHashMap<String, Database>,
}

impl DatabaseManager {
    pub fn add_database(&mut self, database: Database) {
        self.databases.insert(database.name.clone(), database);
    }

    pub fn remove_database(&mut self, database_name: &str) -> bool {
        self.databases.remove(database_name).is_some()
    }
    
    pub fn get_database(&self, name: &str) -> Option<&Database> {
        self.databases.get(name)
    }
    
    pub fn get_database_mut(&mut self, name: &str) -> Option<&mut Database> {
        self.databases.get_mut(name)
    }
}

