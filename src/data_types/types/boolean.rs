
#[derive(Clone)]
pub struct BooleanDataType;
impl BooleanDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<bool>() {
            Ok(b) => { bytes.push(b as u8); Ok(())},
            Err(e) => Err(format!("Failed to parse boolean data type {}", e)),
        }
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        s.push_str(&format!("{}", raw_bytes[0] != 0));
    }
    
    pub fn fixed_size() -> usize {
        1
    }
    
    pub fn save_to(data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}


