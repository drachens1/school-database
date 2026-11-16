use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct SmallIntDataType;
impl DataType for SmallIntDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        match text.parse::<i16>() {
            Ok(smallint) => { bytes.extend_from_slice(&smallint.to_le_bytes()); Ok(())},
            Err(e) => Err(format!("Failed to parse small int data type {}", e)),
        }
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        let smallint = i16::from_le_bytes(raw_bytes.try_into().unwrap());
        s.push_str(&format!("{}", smallint));
    }
    
    fn fixed_size(&self) -> usize {
        2
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}


