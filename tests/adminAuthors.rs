use app::accounts::User;
use app::blog::{Post, Redirect};
use app::http::handlers::admin::authors;
use laravel::testing::prelude::*;

const PASSWORD: &str = "Password1!secret";

#[laravel::test]
async fn guestsCannotSeeAuthors(app: Application) -> laravel::Result<()> {
    app.get("/admin/authors").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn theIndexSearchesAndMarksWhoCanBeDeleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory()
        .state(|u, _| u.name("Admin").slug(Some("admin")).email("admin@example.com"))
        .create()
        .await?;
    let empty = User::factory()
        .state(|u, _| u.name("Agent 0").slug(Some("agent-0")).email("agent-zero@example.com"))
        .create()
        .await?;
    let busy = User::factory()
        .state(|u, _| {
            u.name("Busy Writer")
                .slug(Some("busy-writer"))
                .email("busy@example.com")
        })
        .create()
        .await?;
    Post::factory().for_(Post::author, &busy).create().await?;

    app.get("/admin/authors?search=0")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/authors/Index")
        .equals("authors.total", 1)
        .equals("authors.data.0.id", empty.id);

    app.get("/admin/authors")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("authors.data.0.name", "Admin")
        .equals("authors.data.0.can_delete", false)
        .equals("authors.data.1.name", "Agent 0")
        .equals("authors.data.1.can_delete", true)
        .equals("authors.data.2.name", "Busy Writer")
        .equals("authors.data.2.posts_count", 1)
        .equals("authors.data.2.can_delete", false);

    Ok(())
}

#[laravel::test]
async fn creatingAnAuthorSlugifiesTheSlugAndVerifiesThem(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/admin/authors")
        .acting_as(&admin)
        .form([
            ("name", "Jane Writer"),
            ("slug", "Hello World"),
            ("email", "Jane@Example.com"),
            ("password", PASSWORD),
            ("bio", "Writes about product."),
            ("website_url", "https://jane.example"),
        ])
        .await
        .assert_redirect_to(route!(authors::index)?);

    let author = User::query()
        .filter(User::email.eq("jane@example.com"))
        .first()
        .await?
        .expect("author was created");

    assert_eq!(author.slug.as_deref(), Some("hello-world"));
    assert_eq!(author.bio.as_deref(), Some("Writes about product."));
    assert!(author.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn aNewAuthorNeedsAPasswordAndValidUrls(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.post("/admin/authors")
        .acting_as(&admin)
        .from("/admin/authors")
        .form([
            ("name", "No Pass"),
            ("email", "nopass@example.com"),
            ("x_url", "not a url"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password", "x_url"]);

    Ok(())
}

#[laravel::test]
async fn renamingASlugRedirectsTheOldProfile(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let author = User::factory()
        .state(|u, _| u.slug(Some("old-author")))
        .create()
        .await?;
    let passwordBefore = author.password.clone();

    app.put(format!("/admin/authors/{}", author.id))
        .acting_as(&admin)
        .form([
            ("name", "New Name"),
            ("slug", "new-author"),
            ("email", author.email.as_str()),
            ("password", ""),
        ])
        .await
        .assert_redirect_to(route!(authors::index)?);

    let author = author.fresh().await?.expect("author exists");
    assert_eq!(author.name, "New Name");
    assert_eq!(author.slug.as_deref(), Some("new-author"));
    assert_eq!(author.password, passwordBefore);

    let redirect = Redirect::query()
        .filter(Redirect::from_path.eq("/blog/authors/old-author"))
        .first()
        .await?
        .expect("redirect was created");
    assert_eq!(redirect.to_path, "/blog/authors/new-author");
    assert_eq!(redirect.status_code, 301);

    app.get("/blog/authors/old-author")
        .await
        .assert_redirect_to("/blog/authors/new-author");

    Ok(())
}

#[laravel::test]
async fn adminsCannotDeleteThemselvesOrAuthorsWithPosts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let busy = User::factory().create().await?;
    Post::factory().for_(Post::author, &busy).create().await?;

    app.delete(format!("/admin/authors/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.delete(format!("/admin/authors/{}", busy.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn adminsCanDeleteAuthorsWithoutPosts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let author = User::factory().create().await?;

    app.delete(format!("/admin/authors/{}", author.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(route!(authors::index)?);

    assert!(author.fresh().await?.is_none());

    Ok(())
}
