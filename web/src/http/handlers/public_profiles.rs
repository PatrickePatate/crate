use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::wishes;
use crate::models::{User, Vinyl};

#[laravel::input]
#[validate(authenticated)]
pub struct Visibility {
    #[serde(default)]
    public: bool,
    #[transform(lowercase)]
    #[validate(required, min_length(2), max_length(30), regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z"), unique(User::handle, ignore = user))]
    handle: String,
}

pub async fn show(Params(handle): Params<String>, request: Request) -> laravel::Result<Page> {
    let owner = User::find_by_handle(&handle).await?.or_abort(404)?;
    laravel::abort_unless(owner.public, 404)?;

    let vinyls: Vec<_> = Vinyl::owned_by(&owner).get().await?.iter().map(Vinyl::public).collect();

    let viewer = request.user::<User>().await?;
    let signed_in = viewer.is_some();
    let (wishes, owned) = match &viewer {
        Some(me) => wishes::viewer_state(me).await?,
        None => Default::default(),
    };

    Ok(inertia::render("PublicCollection", props! { owner => owner.name, vinyls, signed_in, wishes, owned }))
}

pub async fn update(Authenticated(mut user): Authenticated<User>, Valid(form): Valid<Visibility>) -> laravel::Result<Redirect> {
    update!(user { public: form.public, handle: form.handle }).await?;

    inertia::flash("toast", "Profil enregistré")?;

    Ok(Redirect::back())
}
