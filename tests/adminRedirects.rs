use app::accounts::User;
use app::blog::Redirect;
use app::http::handlers::admin::redirects;
use laravel::testing::prelude::*;

async fn find(from_path: &str) -> laravel::Result<Option<Redirect>> {
    Redirect::query()
        .filter(Redirect::from_path.eq(from_path))
        .first()
        .await
}

#[laravel::test]
async fn guestsCannotSeeRedirects(app: Application) -> laravel::Result<()> {
    app.get("/admin/redirects").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn theIndexSearchesBothPathsIncludingTheStringZero(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let matching = Redirect::factory()
        .state(|r, _| r.from_path("/legacy-0").to_path("/new"))
        .create()
        .await?;
    Redirect::factory()
        .state(|r, _| r.from_path("/legacy-a").to_path("/other"))
        .create()
        .await?;

    app.get("/admin/redirects?search=0")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/redirects/Index")
        .equals("filters.search", "0")
        .equals("redirects.total", 1)
        .equals("redirects.data.0.id", matching.id);

    Ok(())
}

#[laravel::test]
async fn creatingStoresNormalizedPathsAndDefaultsTo301(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/redirects")
        .acting_as(&user)
        .form([("from_path", "/from/"), ("to_path", "https://example.com/to/")])
        .await
        .assert_redirect_to(route!(redirects::index)?);

    let redirect = find("/from").await?.expect("redirect was created");
    assert_eq!(redirect.to_path, "/to");
    assert_eq!(redirect.status_code, 301);

    app.post("/admin/redirects")
        .acting_as(&user)
        .form([
            ("from_path", "/temp"),
            ("to_path", "/elsewhere"),
            ("status_code", "302"),
        ])
        .await
        .assert_redirect_to(route!(redirects::index)?);

    assert_eq!(find("/temp").await?.expect("created").status_code, 302);

    Ok(())
}

#[laravel::test]
async fn normalizedPathsAreCheckedForDuplicatesAndSelfRedirects(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Redirect::factory()
        .state(|r, _| r.from_path("/old").to_path("/new"))
        .create()
        .await?;

    for (from, to, field) in [
        ("/old/", "/another", "from_path"),
        ("/legacy/", "/legacy", "to_path"),
        ("", "/ok", "from_path"),
        ("/ok", "", "to_path"),
    ] {
        app.post("/admin/redirects")
            .acting_as(&user)
            .from("/admin/redirects")
            .form([("from_path", from), ("to_path", to), ("status_code", "301")])
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    app.post("/admin/redirects")
        .acting_as(&user)
        .from("/admin/redirects")
        .form([("from_path", "/a"), ("to_path", "/b"), ("status_code", "303")])
        .await
        .assert_redirect_back_with_errors(&["status_code"]);

    Ok(())
}

#[laravel::test]
async fn editingKeepsItsOwnPathUnique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let redirect = Redirect::factory()
        .state(|r, _| r.from_path("/mine").to_path("/a"))
        .create()
        .await?;

    app.get(format!("/admin/redirects/{}/edit", redirect.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/redirects/Edit")
        .equals("redirect.from_path", "/mine");

    app.put(format!("/admin/redirects/{}", redirect.id))
        .acting_as(&user)
        .form([("from_path", "/mine"), ("to_path", "/b"), ("status_code", "308")])
        .await
        .assert_redirect_to(route!(redirects::index)?);

    let redirect = redirect.fresh().await?.expect("redirect exists");
    assert_eq!(redirect.to_path, "/b");
    assert_eq!(redirect.status_code, 308);

    app.delete(format!("/admin/redirects/{}", redirect.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(redirects::index)?);

    assert!(redirect.fresh().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn configuredRedirectsApplyToUnknownPaths(app: Application) -> laravel::Result<()> {
    Redirect::factory()
        .state(|r, _| r.from_path("/legacy-landing").to_path("/blog"))
        .create()
        .await?;

    app.get("/legacy-landing/")
        .await
        .assert_status(301)
        .assert_redirect_to("/blog");

    Ok(())
}

#[laravel::test]
async fn configuredRedirectsWinOverExistingRoutes(app: Application) -> laravel::Result<()> {
    Redirect::factory()
        .state(|r, _| r.from_path("/login").to_path("/elsewhere").status_code(302_i16))
        .create()
        .await?;

    app.get("/login")
        .await
        .assert_status(302)
        .assert_redirect_to("/elsewhere");

    Ok(())
}

#[laravel::test]
async fn theHealthCheckIsNeverRedirected(app: Application) -> laravel::Result<()> {
    Redirect::factory()
        .state(|r, _| r.from_path("/up").to_path("/blog"))
        .create()
        .await?;

    app.get("/up").await.assert_ok();

    Ok(())
}
