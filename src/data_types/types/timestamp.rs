use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct TimeStampDataType;
impl DataType for TimeStampDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let mut split_type = text.splitn(2, " ");

        if let Some(date) = split_type.next() {
            let mut date_split = date.splitn(3, " ");

            if let (Some(year_s), Some(month_s), Some(day_s)) = (date_split.next(), date_split.next(), date_split.next()) {
                if let Ok(year) = year_s.parse::<u16>() {
                    bytes.extend_from_slice(&year.to_le_bytes());
                }
                if let Ok(month) = month_s.parse::<u8>() {
                    bytes.push(month);
                }
                if let Ok(day) = day_s.parse::<u8>() {
                    bytes.push(day);
                }
            }
        }

        if let Some(day) = split_type.next() {
            let mut day_split = day.splitn(3, " ");

            if let (Some(hour_s), Some(minute_s), Some(second_s)) = (day_split.next(), day_split.next(), day_split.next()) {
                if let Ok(hour) = hour_s.parse::<u8>() {
                    bytes.push(hour);
                }
                if let Ok(minute) = minute_s.parse::<u8>() {
                    bytes.push(minute);
                }
                if let Ok(second) = second_s.parse::<u8>() {
                    bytes.push(second);
                }//27
            }
        }

        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        let year = u16::from_le_bytes([raw_bytes[0], raw_bytes[1]]);
        let month = raw_bytes[2];
        let day = raw_bytes[3];

        let hour = raw_bytes[4];
        let minute = raw_bytes[5];
        let second = raw_bytes[6];
        s.push_str(&format!("{}:{}:{} {}:{}:{}", year, month, day, hour, minute, second));

    }
    
    fn fixed_size(&self) -> usize {
        7
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
