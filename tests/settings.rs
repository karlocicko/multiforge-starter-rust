use app::accounts::User;
use app::http::handlers::auth::passwordConfirmation;
use app::http::handlers::settings::profile;
use laravel::testing::prelude::*;

#[laravel::test]
async fn theProfilePageIsDisplayed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Profile")
        .equals("mustVerifyEmail", false);

    Ok(())
}

#[laravel::test]
async fn changingTheEmailClearsItsVerification(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "test@example.com")])
        .await
        .assert_redirect_to(route!(profile::edit)?)
        .assert_valid(&["name", "email"]);

    let user = user.fresh().await?.expect("user exists");

    assert_eq!(user.name, "Test User");
    assert_eq!(user.email, "test@example.com");
    assert!(user.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn keepingTheEmailKeepsItsVerification(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to(route!(profile::edit)?);

    assert!(user.fresh().await?.expect("user exists").email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn theEmailMustNotBelongToAnotherUser(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("name", "Test User"), ("email", other.email.as_str())])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn accountsCanNotBeDeleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_status(405);

    assert!(user.fresh().await?.is_some());

    Ok(())
}

#[laravel::test]
async fn theSecurityPageRequiresARecentPasswordConfirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(passwordConfirmation::show)?);

    let confirmed = app
        .post("/user/confirm-password")
        .acting_as(&user)
        .with_session(json!({ "auth": { "password_confirmation_destination": "/settings/security" } }))
        .form([("password", "password")])
        .await;

    confirmed.assert_redirect_to("/settings/security");

    app.get("/settings/security")
        .acting_as(&user)
        .with_cookies_from(&confirmed)
        .await
        .assert_inertia()
        .component("settings/Security");

    Ok(())
}

#[laravel::test]
async fn aWrongPasswordDoesNotConfirm(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .from("/user/confirm-password")
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    Ok(())
}

#[laravel::test]
async fn thePasswordCanBeUpdated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/security")
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.post("/logout").acting_as(&user).await;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn theCurrentPasswordMustBeCorrectToUpdateIt(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/security")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    Ok(())
}
