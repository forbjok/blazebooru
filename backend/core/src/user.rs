use std::sync::LazyLock;

use anyhow::anyhow;
use argon2::{Argon2, PasswordHasher};
use regex::Regex;

use blazebooru_models::local as lm;
use blazebooru_models::view as vm;
use blazebooru_store::models as dbm;

use super::BlazeBooruCore;

static RE_VALID_USERNAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\d\w_]+$").unwrap());

impl BlazeBooruCore {
    pub async fn create_user(&self, user: lm::NewUser<'_>) -> Result<i32, anyhow::Error> {
        if user.password.is_empty() {
            return Err(anyhow!("Password can not be blank"));
        }

        if !RE_VALID_USERNAME.is_match(&user.name) {
            return Err(anyhow!(
                "Username can only contain alphanumeric characters and underscores"
            ));
        }

        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(user.password.as_bytes())
            .map_err(|err| anyhow!("{err}"))?;

        let user = dbm::NewUser {
            name: Some(user.name.into()),
            password_hash: Some(password_hash.to_string()),
        };

        let user = self.store.create_user(&user).await?;

        Ok(user.id)
    }

    pub async fn get_user_by_name(&self, name: &str) -> Result<Option<vm::User>, anyhow::Error> {
        let user = self.store.get_user_by_name(name).await?;

        Ok(user.map(vm::User::from))
    }

    pub async fn get_user_profile(&self, user_id: i32) -> Result<Option<vm::User>, anyhow::Error> {
        let user = self.store.get_user(user_id).await?;

        Ok(user.map(vm::User::from))
    }
}
