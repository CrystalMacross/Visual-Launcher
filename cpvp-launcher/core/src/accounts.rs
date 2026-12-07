//! Signed-in Minecraft accounts. `accounts.json` holds only what the UI shows (name, UUID, skin link);
//! tokens are in the keychain.

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::auth::{self, Session};
use crate::error::{coded, Result};
use crate::keychain::SecretStore;
use crate::launch::LaunchAuth;
use crate::{fsutil, now_secs, Paths};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    /// UUID without dashes.
    pub uuid: String,
    pub name: String,
    pub skin_url: Option<String>,
    pub added: u64,
    pub last_used: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredSession {
    token: String,
    expires_at: u64,
}

impl Drop for StoredSession {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.token.zeroize();
    }
}

pub struct Accounts {
    paths: Paths,
    store: Arc<dyn SecretStore>,
    list: Mutex<Vec<Account>>,
    refresh_lock: tokio::sync::Mutex<()>,
}

fn refresh_key(uuid: &str) -> String {
    format!("{uuid}:msa-refresh")
}

fn session_key(uuid: &str) -> String {
    format!("{uuid}:mc-session")
}

impl Accounts {
    pub fn load(paths: Paths, store: Arc<dyn SecretStore>) -> Self {
        let list = fsutil::read_json::<Vec<Account>>(&paths.accounts_file()).ok().flatten().unwrap_or_default();
        Self { paths, store, list: Mutex::new(list), refresh_lock: tokio::sync::Mutex::new(()) }
    }

    pub fn store(&self) -> &Arc<dyn SecretStore> {
        &self.store
    }

    pub fn list(&self) -> Vec<Account> {
        self.list.lock().unwrap().clone()
    }

    pub fn get(&self, uuid: &str) -> Option<Account> {
        self.list.lock().unwrap().iter().find(|a| a.uuid == uuid).cloned()
    }

    fn save(&self, list: &[Account]) -> Result<()> {
        fsutil::write_private(&self.paths.accounts_file(), &serde_json::to_vec_pretty(list)?)
    }

    /// Stores a fresh sign-in.
    pub fn add(&self, session: &Session) -> Result<Account> {
        let uuid = session.profile.id.clone();
        self.store.set(&refresh_key(&uuid), &session.refresh_token)?;
        self.store_session(&uuid, &session.mc_token, session.mc_expires_at)?;
        let mut list = self.list.lock().unwrap();
        let added = list.iter().find(|a| a.uuid == uuid).map(|a| a.added).unwrap_or_else(now_secs);
        list.retain(|a| a.uuid != uuid);
        let account = Account {
            uuid,
            name: session.profile.name.clone(),
            skin_url: session.profile.skin_url.clone(),
            added,
            last_used: Some(now_secs()),
        };
        list.insert(0, account.clone());
        self.save(&list)?;
        Ok(account)
    }

    fn store_session(&self, uuid: &str, token: &str, expires_at: u64) -> Result<()> {
        let stored = StoredSession { token: token.to_owned(), expires_at };
        let json = Zeroizing::new(serde_json::to_string(&stored)?);
        self.store.set(&session_key(uuid), &json)
    }

    /// Signs an account out: its tokens are deleted from the keychain, its cached head from the disk.
    pub fn remove(&self, uuid: &str) -> Result<()> {
        self.store.delete(&refresh_key(uuid))?;
        self.store.delete(&session_key(uuid))?;
        let _ = std::fs::remove_file(self.paths.cache().join("avatars").join(format!("{uuid}.png")));
        let mut list = self.list.lock().unwrap();
        list.retain(|a| a.uuid != uuid);
        self.save(&list)
    }

    pub fn remove_all(&self) -> Result<()> {
        for account in self.list() {
            self.remove(&account.uuid)?;
        }
        fsutil::remove_all(&self.paths.accounts_file())?;
        Ok(())
    }

    /// Whether a refresh token is stored (false after a restart without keychain).
    pub fn has_tokens(&self, uuid: &str) -> bool {
        matches!(self.store.get(&refresh_key(uuid)), Ok(Some(_)))
    }

    /// A Minecraft token that is valid for at least ten more minutes: the stored one, or a refreshed one.
    pub async fn launch_auth(&self, http: &reqwest::Client, client_id: Option<&str>, uuid: &str) -> Result<LaunchAuth> {
        let _guard = self.refresh_lock.lock().await;
        let account = self.get(uuid).ok_or_else(|| coded("auth.relogin", "unknown account"))?;
        if let Some(json) = self.store.get(&session_key(uuid))? {
            if let Ok(stored) = serde_json::from_str::<StoredSession>(&json) {
                if stored.expires_at > now_secs() + 600 {
                    self.touch(uuid);
                    return Ok(LaunchAuth {
                        name: account.name,
                        uuid: account.uuid,
                        access_token: Zeroizing::new(stored.token.clone()),
                    });
                }
            }
        }
        let client_id = client_id.ok_or_else(|| coded("auth.no_client_id", "no Microsoft app id configured"))?;
        let refresh_token =
            self.store.get(&refresh_key(uuid))?.ok_or_else(|| coded("auth.relogin", "please sign in again"))?;
        let session = auth::refresh(http, client_id, &refresh_token).await?;
        if session.profile.id != account.uuid {
            return Err(coded("auth.relogin", "the account changed"));
        }
        self.store.set(&refresh_key(uuid), &session.refresh_token)?;
        self.store_session(uuid, &session.mc_token, session.mc_expires_at)?;
        {
            let mut list = self.list.lock().unwrap();
            if let Some(a) = list.iter_mut().find(|a| a.uuid == uuid) {
                a.name = session.profile.name.clone();
                a.skin_url = session.profile.skin_url.clone();
                a.last_used = Some(now_secs());
            }
            self.save(&list)?;
        }
        Ok(LaunchAuth { name: session.profile.name, uuid: session.profile.id, access_token: session.mc_token })
    }

    fn touch(&self, uuid: &str) {
        let mut list = self.list.lock().unwrap();
        if let Some(a) = list.iter_mut().find(|a| a.uuid == uuid) {
            a.last_used = Some(now_secs());
        }
        let _ = self.save(&list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::Profile;
    use crate::keychain::MemoryStore;

    fn session(name: &str) -> Session {
        Session {
            refresh_token: Zeroizing::new("refresh-token-value-123".into()),
            mc_token: Zeroizing::new("mc-token-value-1234567".into()),
            mc_expires_at: now_secs() + 86_400,
            profile: Profile { id: "0123456789abcdef0123456789abcdef".into(), name: name.into(), skin_url: None },
        }
    }

    #[tokio::test]
    async fn tokens_stay_out_of_files() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::new(dir.path());
        let store: Arc<dyn SecretStore> = Arc::new(MemoryStore::default());
        let accounts = Accounts::load(paths.clone(), store.clone());
        let account = accounts.add(&session("Steve")).unwrap();
        assert_eq!(account.name, "Steve");

        let file = std::fs::read_to_string(paths.accounts_file()).unwrap();
        assert!(file.contains("Steve"));
        assert!(!file.contains("token-value"), "{file}");

        // a valid stored session is used without any network
        let http = crate::http::client().unwrap();
        let auth = accounts.launch_auth(&http, None, &account.uuid).await.unwrap();
        assert_eq!(auth.access_token.as_str(), "mc-token-value-1234567");

        // the same account signing in again replaces the entry
        accounts.add(&session("Alex")).unwrap();
        assert_eq!(accounts.list().len(), 1);
        assert_eq!(accounts.list()[0].name, "Alex");

        accounts.remove(&account.uuid).unwrap();
        assert!(accounts.list().is_empty());
        assert!(store.get(&refresh_key(&account.uuid)).unwrap().is_none());
        assert!(store.get(&session_key(&account.uuid)).unwrap().is_none());
        assert_eq!(accounts.launch_auth(&http, None, &account.uuid).await.unwrap_err().code(), "auth.relogin");
    }
}
