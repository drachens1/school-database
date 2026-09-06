use std::collections::HashMap;
use crate::command::accounts::account::Account;

pub struct AccountManager {
    accounts: HashMap<String, Account>,
}

impl AccountManager {
    pub fn new() -> Self {
        Self {
            accounts: todo!(),
        }
    }

    pub fn add_account(&mut self, account: Account) {
        self.accounts.insert(account.name.clone(), account);
    }

    pub fn remove_account(&mut self, account_username: String) {
        self.accounts.remove(&account_username);
    }
}
