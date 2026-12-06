use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::head::{Head, Robots};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::auth::{
    email_verification, password_confirmation, password_resets, registration, sessions, verification_notifications,
};
use crate::http::handlers::settings::{profile, security};
use crate::http::handlers::{admin, welcome};
use crate::http::middleware::normalize_input::{normalize_redirect_paths, slugify_slug};
use crate::http::middleware::password_confirmation::require_password;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show).with_head(Head::new().title("Home"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in"));
        route.post("/login", sessions::store);
        route
            .get("/register", registration::create)
            .with_head(Head::new().title("Register"));
        route.post("/register", registration::store);
        route
            .get("/forgot-password", password_resets::create)
            .with_head(Head::new().title("Forgot password"));
        route
            .post("/forgot-password", password_resets::store)
            .middleware(Throttle::per_minute(6));
        route
            .get("/reset-password/{token}", password_resets::edit)
            .with_head(Head::new().title("Reset password"));
        route.post("/reset-password", password_resets::update);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route
            .get("/email/verify", email_verification::show)
            .with_head(Head::new().title("Email verification"));
        route
            .get("/email/verify/{id}/{hash}", email_verification::update)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route
            .post("/email/verification-notification", verification_notifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));

        route
            .get("/user/confirm-password", password_confirmation::show)
            .with_head(Head::new().title("Confirm password"));
        route
            .post("/user/confirm-password", password_confirmation::store)
            .middleware(Throttle::per_minute(6).bucket("password-confirmation"));

        route.redirect("/settings", "/settings/profile");
        route
            .get("/settings/profile", profile::edit)
            .with_head(Head::new().title("Profile settings"));
        route.patch("/settings/profile", profile::update);
    });

    route.middleware((Authenticate, RequireVerifiedEmail)).group(|route| {
        route
            .get("/settings/security", security::edit)
            .middleware(require_password)
            .with_head(Head::new().title("Security settings"));
        route
            .put("/settings/password", security::update)
            .middleware(Throttle::per_minute(6));
        route
            .inertia("/settings/appearance", "settings/Appearance")
            .with_head(Head::new().title("Appearance settings"));

        route
            .with_head(Head::new().robots([Robots::NoIndex, Robots::NoFollow]))
            .prefix("/admin")
            .group(|route| {
                route
                    .get("/", admin::dashboard::show)
                    .with_head(Head::new().title("Dashboard"));

                route
                    .get("/categories", admin::categories::index)
                    .with_head(Head::new().title("Categories"));
                route.post("/categories", admin::categories::store);
                route.get("/categories/{category}/edit", admin::categories::edit);
                route.put("/categories/{category}", admin::categories::update);
                route.delete("/categories/{category}", admin::categories::destroy);

                route
                    .get("/redirects", admin::redirects::index)
                    .with_head(Head::new().title("Redirects"));
                route
                    .post("/redirects", admin::redirects::store)
                    .middleware(normalize_redirect_paths);
                route
                    .get("/redirects/{redirect}/edit", admin::redirects::edit)
                    .with_head(Head::new().title("Edit redirect"));
                route
                    .put("/redirects/{redirect}", admin::redirects::update)
                    .middleware(normalize_redirect_paths);
                route.delete("/redirects/{redirect}", admin::redirects::destroy);

                route
                    .get("/authors", admin::authors::index)
                    .with_head(Head::new().title("Authors"));
                route.post("/authors", admin::authors::store).middleware(slugify_slug);
                route
                    .put("/authors/{user}", admin::authors::update)
                    .middleware(slugify_slug);
                route.delete("/authors/{user}", admin::authors::destroy);
            });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
