
#[derive(Clone)]
pub struct Account {
    pub name: String,
    pub password: String,
    pub user_permissions: u8,
    pub disabled: bool,
    pub key: String,
}

impl Account {
    pub fn new(name: String, password: String, user_permissions: u8) -> Self {
        Self {
            name,
            password,
            user_permissions,
            disabled: false,
            key: "emmt".to_string()
        }
    }

    pub fn is_password_correct(&self, password: &str) -> bool {
        self.password == password
    }

    pub fn to_account_session(&self) -> AccountSession {
        AccountSession { name: self.name.clone(), permissions: self.user_permissions }
    }
}

#[derive(Clone)]
pub struct AccountSession {
    pub name: String,
    pub permissions: u8,
}

impl AccountSession {
    pub fn new(name: String, permissions: u8) -> Self {
        Self {
            name,
            permissions
        }
    }
}
