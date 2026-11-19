use crate::data_types::save::save_manager::SaveManager;

impl SaveManager {
    pub fn write_u8(&mut self, byte: u8) {
        self.data.push(byte);
    }

    pub fn write_varuint(&mut self, number: u64) {
        
    }
}
