use crate::data_types::save::save_manager::SaveManager;

impl SaveManager {

    pub fn read_u8(&mut self) -> u8 {
        let b = self.data[self.current_location];
        self.current_location+=1;
        b
    } 

    pub fn read_varuint(&mut self) -> u64 {
        
    }

}
