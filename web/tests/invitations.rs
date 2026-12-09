use app::models::{Invitation, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn sign_up(email: &str) -> [(&'static str, String); 4] {
    [
        ("name", "Ami".into()),
        ("email", email.into()),
        ("password", "un-long-mot-de-passe".into()),
        ("password_confirmation", "un-long-mot-de-passe".into()),
    ]
}

#[laravel::test]
async fn an_invitation_creates_exactly_one_account(app: Application) -> laravel::Result<()> {
    create!(Invitation { code: "abc123" }).await?;

    app.get("/register/nope").await.assert_not_found();
    app.post("/register/nope").form(sign_up("x@example.com")).await.assert_not_found();

    app.post("/register/abc123").form(sign_up("ami@example.com")).await.assert_redirect_to("/").assert_authenticated();
    app.post("/register/abc123").form(sign_up("autre@example.com")).await.assert_not_found();

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/settings").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn members_can_invite_and_issue_a_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/invitations").acting_as(&user).await.assert_redirect();
    assert_eq!(Invitation::query().filter(Invitation::user_id.eq(user.id)).count().await?, 1);

    app.post("/api-token").acting_as(&user).await.assert_redirect();
    assert!(User::find_or_fail(user.id).await?.api_token.is_some());

    Ok(())
}
