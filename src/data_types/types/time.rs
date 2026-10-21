use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct TimeDataType;
impl DataType for TimeDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        if let [hour_s, minute_s, second_s] = text.splitn(3, ":").collect::<Vec<&str>>() {
            if let Ok(hour) = hour_s.parse::<u8>() {
                bytes.push(hour);
            }
            if let Ok(minute) = hour_s.parse::<u8>() {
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
}
