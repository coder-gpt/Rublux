//! On-device accounts. Passwords are stored only as salted Argon2 hashes.

use crate::catalog::{self, Slot};
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const STARTING_BITS: u32 = 1000;
pub const DAILY_BITS: u32 = 100;

#[derive(Debug, Serialize, Deserialize)]
pub struct Account {
    pub username: String,
    password_hash: String,
    pub bits: u32,
    pub owned: BTreeSet<u32>,
    pub equipped: BTreeSet<u32>,
    pub skin: usize,
    pub favorites: BTreeSet<u32>,
    pub recent: Vec<u32>,
    pub last_claim_day: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Data {
    accounts: BTreeMap<String, Account>,
    session: Option<String>,
}

pub struct Store {
    path: PathBuf,
    data: Data,
}

pub type Outcome = Result<(), String>;

fn hash(password: &str) -> Result<String, String> {
    Argon2::default()
        .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|h| h.to_string())
        .map_err(|_| "Could not secure that password.".into())
}

fn verify(password: &str, stored: &str) -> bool {
    PasswordHash::new(stored)
        .is_ok_and(|h| Argon2::default().verify_password(password.as_bytes(), &h).is_ok())
}

fn check_username(name: &str) -> Outcome {
    if !(3..=20).contains(&name.chars().count()) {
        return Err("Username must be 3 to 20 characters.".into());
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Use only letters, numbers and underscores.".into());
    }
    if name.starts_with('_') || name.ends_with('_') {
        return Err("Username can't start or end with an underscore.".into());
    }
    Ok(())
}

fn check_password(password: &str) -> Outcome {
    if password.chars().count() < 8 {
        return Err("Password must be at least 8 characters.".into());
    }
    Ok(())
}

impl Store {
    /// Opens the save file. An unreadable save is kept as `*.bad` rather than overwritten.
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join("rublux.json");
        let data = match std::fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(data) => data,
                Err(_) => {
                    std::fs::rename(&path, path.with_extension("bad"))?;
                    Data::default()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data::default(),
            Err(e) => return Err(e),
        };
        Ok(Self { path, data })
    }

    fn save(&self) -> Outcome {
        let tmp = self.path.with_extension("tmp");
        serde_json::to_vec(&self.data)
            .map_err(std::io::Error::from)
            .and_then(|bytes| std::fs::write(&tmp, bytes))
            .and_then(|()| std::fs::rename(&tmp, &self.path))
            .map_err(|_| "Couldn't save. Check your free storage.".into())
    }

    pub fn current(&self) -> Option<&Account> {
        self.data.accounts.get(self.data.session.as_ref()?)
    }

    fn current_mut(&mut self) -> Result<&mut Account, String> {
        self.data
            .session
            .as_ref()
            .and_then(|key| self.data.accounts.get_mut(key))
            .ok_or_else(|| "Please log in again.".into())
    }

    pub fn sign_up(&mut self, username: &str, password: &str, confirm: &str) -> Outcome {
        let username = username.trim();
        check_username(username)?;
        check_password(password)?;
        if password != confirm {
            return Err("Passwords don't match.".into());
        }
        let key = username.to_ascii_lowercase();
        if self.data.accounts.contains_key(&key) {
            return Err("That username is taken on this device.".into());
        }
        let starters: BTreeSet<u32> = catalog::ITEMS.iter().filter(|i| i.price == 0).map(|i| i.id).collect();
        let account = Account {
            username: username.to_string(),
            password_hash: hash(password)?,
            bits: STARTING_BITS,
            equipped: starters.clone(),
            owned: starters,
            skin: 0,
            favorites: BTreeSet::new(),
            recent: Vec::new(),
            last_claim_day: 0,
        };
        self.data.accounts.insert(key.clone(), account);
        self.data.session = Some(key);
        self.save()
    }

    pub fn log_in(&mut self, username: &str, password: &str) -> Outcome {
        let key = username.trim().to_ascii_lowercase();
        if !self.data.accounts.get(&key).is_some_and(|a| verify(password, &a.password_hash)) {
            return Err("Wrong username or password.".into());
        }
        self.data.session = Some(key);
        self.save()
    }

    pub fn log_out(&mut self) -> Outcome {
        self.data.session = None;
        self.save()
    }

    pub fn change_password(&mut self, old: &str, new: &str) -> Outcome {
        check_password(new)?;
        let account = self.current_mut()?;
        if !verify(old, &account.password_hash) {
            return Err("Current password is wrong.".into());
        }
        account.password_hash = hash(new)?;
        self.save()
    }

    pub fn delete_account(&mut self, password: &str) -> Outcome {
        if !verify(password, &self.current_mut()?.password_hash) {
            return Err("Password is wrong.".into());
        }
        if let Some(key) = self.data.session.take() {
            self.data.accounts.remove(&key);
        }
        self.save()
    }

    pub fn buy(&mut self, id: u32) -> Outcome {
        let item = catalog::item(id).ok_or("That item doesn't exist.")?;
        let account = self.current_mut()?;
        if account.owned.contains(&id) {
            return Err("You already own this.".into());
        }
        account.bits = account.bits.checked_sub(item.price).ok_or("Not enough Bits.")?;
        account.owned.insert(id);
        self.save()
    }

    /// Wears an owned item, or takes it off. One item per slot.
    pub fn toggle_equip(&mut self, id: u32) -> Outcome {
        let item = catalog::item(id).ok_or("That item doesn't exist.")?;
        let account = self.current_mut()?;
        if !account.owned.contains(&id) {
            return Err("Get this item from the Catalog first.".into());
        }
        if !account.equipped.remove(&id) {
            account.equipped.retain(|other| catalog::item(*other).is_some_and(|o| o.slot != item.slot));
            account.equipped.insert(id);
        }
        self.save()
    }

    pub fn set_skin(&mut self, index: usize) -> Outcome {
        if index >= catalog::SKIN_TONES.len() {
            return Err("Unknown color.".into());
        }
        self.current_mut()?.skin = index;
        self.save()
    }

    pub fn toggle_favorite(&mut self, id: u32) -> Outcome {
        let account = self.current_mut()?;
        if !account.favorites.remove(&id) {
            account.favorites.insert(id);
        }
        self.save()
    }

    pub fn visit(&mut self, id: u32) -> Outcome {
        let account = self.current_mut()?;
        account.recent.retain(|other| *other != id);
        account.recent.insert(0, id);
        account.recent.truncate(6);
        self.save()
    }

    pub fn claim_daily(&mut self, today: u64) -> Outcome {
        let account = self.current_mut()?;
        if account.last_claim_day >= today {
            return Err("Already claimed. Come back tomorrow.".into());
        }
        account.last_claim_day = today;
        account.bits = account.bits.saturating_add(DAILY_BITS);
        self.save()
    }

    /// The id worn in a slot, if any.
    pub fn equipped_in(&self, slot: Slot) -> Option<&'static catalog::Item> {
        self.current()?.equipped.iter().filter_map(|id| catalog::item(*id)).find(|i| i.slot == slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rublux-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn sign_up_log_in_and_persist() {
        let dir = temp("auth");
        let mut s = Store::open(&dir).unwrap();
        assert!(s.sign_up("ab", "password1", "password1").is_err());
        assert!(s.sign_up("builder", "short", "short").is_err());
        assert!(s.sign_up("builder", "password1", "password2").is_err());
        s.sign_up("Builder", "password1", "password1").unwrap();
        assert!(s.sign_up("BUILDER", "password1", "password1").is_err());
        let saved = std::fs::read_to_string(dir.join("rublux.json")).unwrap();
        assert!(!saved.contains("password1"));
        s.log_out().unwrap();
        assert!(s.log_in("builder", "nope-nope").is_err());
        s.log_in(" builder ", "password1").unwrap();
        assert_eq!(Store::open(&dir).unwrap().current().unwrap().username, "Builder");
    }

    #[test]
    fn buying_and_wearing() {
        let mut s = Store::open(&temp("shop")).unwrap();
        s.sign_up("shopper", "password1", "password1").unwrap();
        assert!(s.toggle_equip(3).is_err());
        s.buy(3).unwrap();
        assert!(s.buy(3).is_err());
        assert!(s.buy(42).is_err(), "cannot overspend");
        assert_eq!(s.current().unwrap().bits, STARTING_BITS - 750);
        s.toggle_equip(1).unwrap();
        s.toggle_equip(1).unwrap();
        s.toggle_equip(3).unwrap();
        assert_eq!(s.equipped_in(Slot::Hat).unwrap().id, 3);
        s.claim_daily(10).unwrap();
        assert!(s.claim_daily(10).is_err());
    }

    #[test]
    fn delete_needs_password() {
        let mut s = Store::open(&temp("delete")).unwrap();
        s.sign_up("goner", "password1", "password1").unwrap();
        assert!(s.delete_account("wrong-one").is_err());
        s.delete_account("password1").unwrap();
        assert!(s.current().is_none());
        assert!(s.log_in("goner", "password1").is_err());
    }

    #[test]
    fn damaged_save_is_kept() {
        let dir = temp("bad");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("rublux.json"), "{oops").unwrap();
        assert!(Store::open(&dir).unwrap().current().is_none());
        assert!(dir.join("rublux.bad").exists());
    }

    #[test]
    fn catalog_ids_are_unique() {
        let ids: BTreeSet<_> = catalog::ITEMS.iter().map(|i| i.id).collect();
        assert_eq!(ids.len(), catalog::ITEMS.len());
    }
}
