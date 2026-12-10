use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::db::Json;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::Value;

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
    pub theme: String,
    pub handle: Option<String>,
    /// public, friends ou private : voir [`User::visible_to`].
    pub visibility: String,
    pub share_notes: bool,
    pub share_purchase: bool,
    pub share_listening: bool,
    /// Écoute jamais partagée (et présence effacée).
    #[default]
    pub incognito: bool,
    /// Ne pas déranger : aucun message entrant.
    #[default]
    pub dnd: bool,
    /// Écoute en direct {artist, title, album?, source, vinyl_id?}, valable 2 minutes après `listening_at`.
    #[serde(skip)]
    pub listening: Option<Json<Value>>,
    #[serde(skip)]
    pub listening_at: Option<Timestamp>,
    /// Token Discogs partagé par les clients desktop ; en clair, il doit rester utilisable.
    #[serde(skip)]
    pub discogs_token: Option<String>,
    pub bio: Option<String>,
    #[serde(skip)]
    pub avatar: Option<String>,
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
            visibility: "friends",
            share_notes: false,
            share_purchase: false,
            share_listening: true,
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

    /// Qui peut voir le profil : tout le monde, les comptes du serveur, ou seulement soi.
    pub fn visible_to(&self, viewer: Option<&User>) -> bool {
        match self.visibility.as_str() {
            "public" => true,
            "friends" => viewer.is_some(),
            _ => viewer.is_some_and(|v| v.id == self.id),
        }
    }

    /// Pote = amitié acceptée, dans un sens ou l'autre.
    pub async fn is_friend_of(&self, me: &User) -> laravel::Result<bool> {
        Ok(self.id != me.id && crate::models::Friendship::between(self, me).await?.is_some_and(|f| f.accepted_at.is_some()))
    }

    /// Écoute en direct, si récente et autorisée.
    pub fn live_listening(&self) -> Option<Value> {
        if self.incognito || !self.share_listening {
            return None;
        }
        let at = self.listening_at?;
        if at.plus(2.minutes()) < laravel::now().timestamp() {
            return None;
        }
        let mut live = self.listening.as_ref()?.0.clone();
        live["at"] = at.to_string().into();
        Some(live)
    }

    pub async fn find_by_handle(handle: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::handle.eq(handle)).await
    }
}

pub const THEMES: [&str; 3] = ["jazz", "telemetry", "shadcn"];
