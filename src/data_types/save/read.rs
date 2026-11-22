use crate::data_types::save::save_manager::SaveManager;

<<<<<<< HEAD

impl SaveManager {
    
=======
impl SaveManager {

    pub fn read_u8(&mut self) -> u8 {
        let b = self.data[self.current_location];
        self.current_location+=1;
        b
    } 

    pub fn read_varuint(&mut self) -> u64 {
        
    }

>>>>>>> 6c8e3490ef7dd3cb1ba71eca7c4cb18f570c0a0b
}
