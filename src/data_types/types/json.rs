use crate::data_types::data_type::DataType;

pub struct JsonDataType;
impl DataType for JsonDataType {
    fn parse_from(text: &str) -> Result<Vec<u8>, String> {
        Ok(text.as_bytes().to_vec())    
    }

    fn add_to(raw_bytes: &[u8], s: &mut String) {
        if let Ok(json_str) = std::str::from_utf8(raw_bytes) {
            s.push_str(json_str);
        }
    }
}
