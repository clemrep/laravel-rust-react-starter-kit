use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::cache;
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::support::two_factor;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<Encrypted<Vec<String>>>,
    pub two_factor_confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn has_enabled_two_factor_authentication(&self) -> bool {
        self.two_factor_secret.is_some() && self.two_factor_confirmed_at.is_some()
    }

    /// Accepts each authenticator code only once, as RFC 6238 requires...
    pub async fn verify_two_factor_code(&self, code: &str) -> laravel::Result<bool> {
        let Some(secret) = &self.two_factor_secret else {
            return Ok(false);
        };

        let Some(step) = two_factor::verify(secret, code)? else {
            return Ok(false);
        };

        let key = format!("two-factor:last-step:{}", self.id);
        let last_step: Option<u64> = cache::get(&key).await?;

        if last_step.is_some_and(|last_step| step <= last_step) {
            return Ok(false);
        }

        cache::put(&key, step, 5.minutes()).await?;

        Ok(true)
    }

    /// Swaps a used recovery code for a fresh one so each code works only once.
    pub async fn consume_recovery_code(&mut self, code: &str) -> laravel::Result<bool> {
        let mut codes = self.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default();

        let Some(position) = codes.iter().position(|candidate| candidate == code.trim()) else {
            return Ok(false);
        };

        codes[position] = two_factor::recovery_code();

        update!(self {
            two_factor_recovery_codes: codes
        })
        .await?;

        Ok(true)
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn with_two_factor(self) -> Self {
        self.state(|user, _| {
            user.two_factor_secret(two_factor::generate_secret())
                .two_factor_recovery_codes(two_factor::generate_recovery_codes())
                .two_factor_confirmed_at(laravel::now())
        })
    }
}
