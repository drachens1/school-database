
#[derive(Clone)]
pub struct Account {
    pub name: String,
    pub password: String,
}

impl Account {
    pub fn new(name: String, password: String) -> Self {
        Self {
            name,
            password
        }
    }
}

