use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub api_token: Option<String>,
    pub theme: String,
    pub handle: Option<String>,
    pub public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
            theme: "jazz",
        public: false,
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}

impl User {
    /// Existing accounts have no handle until first needed; derive one from the name...
    pub async fn ensure_handle(&mut self) -> laravel::Result<String> {
        if let Some(handle) = &self.handle {
            return Ok(handle.clone());
        }

        let base = self.name.ascii().slug();
        let base = if base.is_empty() { "disquaire".to_string() } else { base.chars().take(30).collect() };
        let mut handle = base.clone();
        let mut n = 1;
        while Self::first_where(Self::handle.eq(handle.as_str())).await?.is_some() {
            n += 1;
            handle = format!("{base}-{n}");
        }

        update!(self { handle: handle.clone() }).await?;

        Ok(handle)
    }

    pub async fn find_by_handle(handle: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::handle.eq(handle)).await
    }
}

pub const THEMES: [&str; 3] = ["jazz", "telemetry", "shadcn"];
