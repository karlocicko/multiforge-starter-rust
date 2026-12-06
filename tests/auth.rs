use app::accounts::User;
use app::http::handlers::admin::dashboard;
use app::http::handlers::auth::{email_verification, sessions};
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_screen_offers_registration_only_before_the_first_user_exists(
    app: Application,
) -> laravel::Result<()> {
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
async fn users_can_log_in_and_land_on_the_dashboard(app: Application) -> laravel::Result<()> {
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
async fn the_login_email_is_case_insensitive(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.to_uppercase().as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_can_not_log_in_with_a_wrong_password(app: Application) -> laravel::Result<()> {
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
async fn logins_are_rate_limited_after_five_failures(app: Application) -> laravel::Result<()> {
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
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_first_user_registers_as_a_verified_admin(app: Application) -> laravel::Result<()> {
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
async fn registration_closes_once_a_user_exists(app: Application) -> laravel::Result<()> {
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
async fn guests_are_sent_to_the_login_page_from_the_admin(app: Application) -> laravel::Result<()> {
    app.get("/admin").await.assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password_with_the_emailed_token(app: Application) -> laravel::Result<()> {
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
async fn a_password_can_not_be_reset_with_an_invalid_token(app: Application) -> laravel::Result<()> {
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
async fn unverified_users_are_sent_to_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification::show)?);

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail");

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email_with_the_emailed_link(app: Application) -> laravel::Result<()> {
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
async fn verified_users_get_no_new_verification_email(app: Application) -> laravel::Result<()> {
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
async fn the_password_confirmation_screen_requires_authentication(app: Application) -> laravel::Result<()> {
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
async fn the_make_admin_command_creates_a_verified_admin(app: Application) -> laravel::Result<()> {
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
