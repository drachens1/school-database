use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct YamlDataType;
impl DataType for YamlDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        bytes.extend_from_slice(text.as_bytes());
        Ok(())    
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        if let Ok(yaml_str) = std::str::from_utf8(raw_bytes) {
            s.push_str(yaml_str);
        }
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
