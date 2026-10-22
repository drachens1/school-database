use crate::command::accounts::account::Account;
use std::collections::HashMap;

pub struct AccountManager {
    accounts: HashMap<String, Account>,
    account_keys: HashMap<String, String>,
}

impl AccountManager {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
            account_keys: HashMap::new(),
        }
    }

    pub fn verify_account_key(&self, key: &str) -> (bool, Option<&Account>) {
        if let Some(username) = self.account_keys.get(key) {
            if let Some(account) = self.accounts.get(username) {
                (true, Some(account))
            } else {
                (false, None)
            }
        } else {
            (false, None)
        }
    }

    pub fn add_account(&mut self, account: Account) {
        self.accounts.insert(account.name.clone(), account);
    }

    pub fn remove_account(&mut self, account_username: &str) {
        self.accounts.remove(account_username);
    }

    pub fn set_account_disabled(&mut self, account_username: &str, disabled: bool) {
        if let Some(act) = self.get_account_mut(account_username) {
            act.disabled = disabled;
        }
    }

    pub fn get_account(&self, account: &str) -> Option<&Account> {
        self.accounts.get(account)
    }

    pub fn get_account_mut(&mut self, account: &str) -> Option<&mut Account> {
        self.accounts.get_mut(account)
    }
}
