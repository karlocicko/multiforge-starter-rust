use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::head::{Head, Robots};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::auth::{
    emailVerification, passwordConfirmation, passwordResets, registration, sessions, verificationNotifications,
};
use crate::http::handlers::settings::{profile, security};
use crate::http::handlers::{admin, blog, welcome};
use crate::http::middleware::normalizeInput::{normalizeRedirectPaths, slugifySlug};
use crate::http::middleware::passwordConfirmation::requirePassword;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show).with_head(Head::new().title("Home"));

    route.get("/robots.txt", blog::robots);
    route.get("/sitemap.xml", blog::sitemap);
    route.get("/blog", blog::index);
    route.get("/blog/category/{category:slug}", blog::category);
    route.get("/blog/authors/{slug}", blog::author);
    route.get("/blog/{slug}", blog::show);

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
            .get("/forgot-password", passwordResets::create)
            .with_head(Head::new().title("Forgot password"));
        route
            .post("/forgot-password", passwordResets::store)
            .middleware(Throttle::per_minute(6));
        route
            .get("/reset-password/{token}", passwordResets::edit)
            .with_head(Head::new().title("Reset password"));
        route.post("/reset-password", passwordResets::update);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route
            .get("/email/verify", emailVerification::show)
            .with_head(Head::new().title("Email verification"));
        route
            .get("/email/verify/{id}/{hash}", emailVerification::update)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route
            .post("/email/verification-notification", verificationNotifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));

        route
            .get("/user/confirm-password", passwordConfirmation::show)
            .with_head(Head::new().title("Confirm password"));
        route
            .post("/user/confirm-password", passwordConfirmation::store)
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
            .middleware(requirePassword)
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
                    .get("/posts", admin::posts::index)
                    .with_head(Head::new().title("Posts"));
                route
                    .get("/posts/create", admin::posts::create)
                    .with_head(Head::new().title("Create post"));
                route.post("/posts", admin::posts::store);
                route.get("/posts/{post}/edit", admin::posts::edit);
                route.put("/posts/{post}", admin::posts::update);
                route.delete("/posts/{post}", admin::posts::destroy);
                route.get("/posts/{post}/preview", admin::posts::preview);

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
                    .middleware(normalizeRedirectPaths);
                route
                    .get("/redirects/{redirect}/edit", admin::redirects::edit)
                    .with_head(Head::new().title("Edit redirect"));
                route
                    .put("/redirects/{redirect}", admin::redirects::update)
                    .middleware(normalizeRedirectPaths);
                route.delete("/redirects/{redirect}", admin::redirects::destroy);

                route
                    .get("/authors", admin::authors::index)
                    .with_head(Head::new().title("Authors"));
                route.post("/authors", admin::authors::store).middleware(slugifySlug);
                route
                    .put("/authors/{user}", admin::authors::update)
                    .middleware(slugifySlug);
                route.delete("/authors/{user}", admin::authors::destroy);

                route
                    .get("/media", admin::media::index)
                    .with_head(Head::new().title("Media"));
                route.post("/media", admin::media::store);
                route.patch("/media/{media}", admin::media::update);
                route.delete("/media/{media}", admin::media::destroy);

                route
                    .get("/settings", admin::settings::edit)
                    .with_head(Head::new().title("Settings"));
                route.put("/settings", admin::settings::update);
            });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
