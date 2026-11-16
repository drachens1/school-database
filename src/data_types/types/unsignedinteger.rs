use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct UIntDataType;
impl DataType for UIntDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<u32>() {
            Ok(unsignedint) => { bytes.extend_from_slice(&unsignedint.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse unsigned integer data type {}", e)),
        }
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        let unsignedint = u32::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", unsignedint));
    }
    
    fn fixed_size(&self) -> usize {
        4
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}


