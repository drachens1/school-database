use crate::data_types::data_type::DataType;

#[derive(Clone)]
pub struct MoneyDataType;
impl DataType for MoneyDataType {
    fn parse_from(&self, text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
        let mut text_split = text.splitn(2, ".");

        if let Some(value) = text_split.next() {
            if let Ok(mut money) = value.parse::<i64>() {
                money *= 1000;
                if let Some(fraction_s) = text_split.next() {
                    if let Ok(fraction) = fraction_s.parse::<i64>() {
                        money += fraction;
                    }
                }

                bytes.extend_from_slice(&money.to_le_bytes());
            }
        }

        Ok(())
    }

    fn add_to(&self, raw_bytes: &[u8], s: &mut String) {
        let money = i64::from_le_bytes(raw_bytes.try_into().unwrap());
        let money_value = money / 1000;
        let money_fraction = (money % 1000).abs();
        s.push_str(&format!("{}.{:03}", money_value, money_fraction));
    }
    
    fn fixed_size(&self) -> usize {
        8
    }
    
    fn save_to(&self, data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    fn load_from(&self, input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
