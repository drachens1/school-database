use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct DecimalDataType;
impl DataType for DecimalDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<f32>() {
            Ok(decimal) => { bytes.extend_from_slice(&decimal.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse decimal data type {}", e)),
        }
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        let bigint = f32::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", bigint));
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


