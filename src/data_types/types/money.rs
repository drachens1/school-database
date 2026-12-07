
#[derive(Clone)]
pub struct MoneyDataType;
impl MoneyDataType {
    pub fn parse_from(text: &str, bytes: &mut Vec<u8>) -> Result<(), String> {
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

    pub fn add_to(raw_bytes: &[u8], s: &mut String) {
        let money = i64::from_le_bytes(raw_bytes.try_into().unwrap());
        let money_value = money / 1000;
        let money_fraction = (money % 1000).abs();
        s.push_str(&format!("{}.{:03}", money_value, money_fraction));
    }
    
    pub fn fixed_size() -> usize {
        8
    }
    
    pub fn save_to(data: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
    
    pub fn load_from(input: &[u8], data: &mut Vec<u8>) -> Result<(), String> {
        Ok(())
    }
}
