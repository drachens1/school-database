
pub struct SaveManager {
    pub data: Vec<u8>,
    pub current_location: usize,
}

impl SaveManager {
    pub fn new() -> Self {
        Self {
            data: vec![],
            current_location: 0
        }
    }
}
