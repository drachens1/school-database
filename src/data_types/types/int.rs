
#[derive(Clone)]
pub struct IntDataType;
impl IntDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<i32>() {
            Ok(int) => { bytes.extend_from_slice(&int.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse int data type {}", e)),
        }
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        let int = i32::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", int));
    }
    
    pub fn fixed_size() -> usize {
        4
    }
    
    pub fn save_to(data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
 