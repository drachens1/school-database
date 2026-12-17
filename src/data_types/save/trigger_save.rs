use crate::{data_types::save::save_manager::SaveManager, database::database::Database, tables::{table::Table, table_helpers::TablePointer}};


pub fn trigger_save(database: &mut Database) {
    for table in database.tables() {
        
    }
}

fn save_table(table: &Table) {
    let mut save_man = SaveManager::new();

    for i in 0..table.row_num {
        let row_data = &table.fixed_data[i*table.row_size.. i+1*table.row_size];
        for col in &table.columns {
            let col_data = &row_data[col.relative_offset..col.relative_end];

            if col.data_type.fixed_size()==0 {
                let (tier, offset) = TablePointer::from_u8(col_data);
                let variable_data = table.get_variable_data(tier, offset);
                
            } else {

            }
        }
    }
}
