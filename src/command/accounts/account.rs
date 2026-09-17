
#[derive(Clone)]
pub struct Account {
    pub name: String,
    pub password: String,
    pub disabled: bool,
    pub key: String,
}

impl Account {
    pub fn new(name: String, password: String, disabled: bool) -> Self {
        Self {
            name,
            password,
            disabled,
            key: "emmt".to_string()
        }
    }

    pub fn is_password_correct(&self, password: &str) -> bool {
        false
    }
}

