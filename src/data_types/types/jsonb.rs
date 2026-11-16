use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct JsonbDataType;
impl DataType for JsonbDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {

        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {

    }
    
    fn fixed_size(&self) -> usize {
        0
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
