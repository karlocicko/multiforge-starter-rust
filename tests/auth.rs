use app::accounts::User;
use app::http::handlers::admin::dashboard;
use app::http::handlers::auth::{emailVerification, sessions};
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn theLoginScreenOffersRegistrationOnlyBeforeTheFirstUserExists(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("canRegister", true);

    User::factory().create().await?;

    app.get("/login").await.assert_inertia().equals("canRegister", false);

    Ok(())
}

#[laravel::test]
async fn usersCanLogInAndLandOnTheDashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "on"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn theLoginEmailIsCaseInsensitive(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.to_uppercase().as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn usersCanNotLogInWithAWrongPassword(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn loginsAreRateLimitedAfterFiveFailures(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_guest();
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn usersCanLogOut(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn theFirstUserRegistersAsAVerifiedAdmin(app: Application) -> laravel::Result<()> {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");

    app.post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    let admin = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("admin was created");

    assert!(admin.email_verified_at.is_some());
    assert_eq!(admin.slug.as_deref(), Some("ada-lovelace"));

    Ok(())
}

#[laravel::test]
async fn registrationClosesOnceAUserExists(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/register").await.assert_not_found();

    app.post("/register")
        .form([
            ("name", "Intruder"),
            ("email", "intruder@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_not_found()
        .assert_guest();

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn guestsAreSentToTheLoginPageFromTheAdmin(app: Application) -> laravel::Result<()> {
    app.get("/admin").await.assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn usersCanResetTheirPasswordWithTheEmailedToken(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.get("/forgot-password").await.assert_ok();

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.clone();

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("email", user.email.as_str());

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn aPasswordCanNotBeResetWithAnInvalidToken(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .from("/reset-password/invalid")
        .form([
            ("token", "invalid"),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn unverifiedUsersAreSentToTheVerificationNotice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(emailVerification::show)?);

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail");

    Ok(())
}

#[laravel::test]
async fn usersCanVerifyTheirEmailWithTheEmailedLink(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = emails[0].mailable().url.clone();

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    assert!(user.fresh().await?.expect("user exists").email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn verifiedUsersGetNoNewVerificationEmail(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    assert!(mail.queued::<VerificationEmail>().is_empty());

    Ok(())
}

#[laravel::test]
async fn thePasswordConfirmationScreenRequiresAuthentication(app: Application) -> laravel::Result<()> {
    app.get("/user/confirm-password")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    let user = create!(User::factory() { name: "Grace" }).await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/ConfirmPassword");

    Ok(())
}

#[laravel::test]
async fn theMakeAdminCommandCreatesAVerifiedAdmin(app: Application) -> laravel::Result<()> {
    app.command("make:admin Grace@Example.com --name=Grace --password=secret-password")
        .await
        .assert_successful()
        .assert_error_output_contains("Admin user [grace@example.com] created successfully.");

    let admin = User::first_where(User::email.eq("grace@example.com"))
        .await?
        .expect("admin was created");

    assert!(admin.email_verified_at.is_some());

    app.command("make:admin grace@example.com --password=short")
        .await
        .assert_failed();

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}
