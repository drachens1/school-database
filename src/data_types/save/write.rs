use crate::data_types::save::save_manager::SaveManager;

<<<<<<< HEAD

impl SaveManager {
    pub fn add_u8(&mut self) {

    }

    pub fn add_i64(&mut self) {
        
    }

    pub fn add_str(&mut self) {

    }

}

=======
impl SaveManager {
    pub fn write_u8(&mut self, byte: u8) {
        self.data.push(byte);
    }

    pub fn write_varuint(&mut self, number: u64) {
        
    }
}
>>>>>>> 6c8e3490ef7dd3cb1ba71eca7c4cb18f570c0a0b
