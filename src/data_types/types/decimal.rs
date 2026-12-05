
#[derive(Clone)]
pub struct DecimalDataType;
impl DecimalDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<f32>() {
            Ok(decimal) => { bytes.extend_from_slice(&decimal.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse decimal data type {}", e)),
        }
    }

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        let bigint = f32::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", bigint));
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


