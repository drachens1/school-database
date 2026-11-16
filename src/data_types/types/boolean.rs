use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct BooleanDataType;
impl DataType for BooleanDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<bool>() {
            Ok(b) => { bytes.push(b as u8); Ok(())},
            Err(e) => Err(format!("Failed to parse boolean data type {}", e)),
        }
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        s.push_str(&format!("{}", raw_bytes[0] != 0));
    }
    
    fn fixed_size(&self) -> usize {
        1
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}


