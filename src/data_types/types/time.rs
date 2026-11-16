use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct TimeDataType;
impl DataType for TimeDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let mut parts = text.splitn(3, ":");
        if let (Some(hour_s), Some(minute_s), Some(second_s)) = (parts.next(), parts.next(), parts.next()) {
            if let Ok(hour) = hour_s.parse::<u8>() {
                bytes.push(hour);
            }
            if let Ok(minute) = minute_s.parse::<u8>() {
                bytes.push(minute);
            }
            if let Ok(second) = second_s.parse::<u8>() {
                bytes.push(second);
            }
        }
        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        let hour = raw_bytes[0];
        let minute = raw_bytes[1];
        let second = raw_bytes[2];
        s.push_str(&format!("{}:{}:{}", hour, minute, second));
    }
    
    fn fixed_size(&self) -> usize {
        3
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
