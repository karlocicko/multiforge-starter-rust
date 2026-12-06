use app::accounts::User;
use app::blog::{Post, PostStatus, Redirect};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn guestsCannotSeePosts(app: Application) -> laravel::Result<()> {
    app.get("/admin/posts").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn theIndexFiltersByStatusAndSearch(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Post::factory()
        .published()
        .state(|p, _| p.title("Rust release notes"))
        .create()
        .await?;
    Post::factory().state(|p, _| p.title("Rust draft")).create().await?;
    Post::factory()
        .published()
        .state(|p, _| p.title("Laravel news"))
        .create()
        .await?;

    app.get("/admin/posts?search=rust&status=published")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/posts/Index")
        .equals("posts.total", 1)
        .equals("posts.data.0.title", "Rust release notes")
        .equals("filters.status", "published");

    Ok(())
}

#[laravel::test]
async fn creatingAPostStoresTheDocumentAndDefaultsTheAuthorToTheEditor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let document = json!({
        "type": "doc",
        "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "Hello" }] }],
    });

    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({ "title": "Hello World", "status": "draft", "content": document }))
        .await
        .assert_redirect();

    let post = Post::query().first().await?.expect("post was created");
    assert_eq!(post.slug, "hello-world");
    assert_eq!(post.user_id, user.id);
    assert_eq!(post.status, PostStatus::Draft);
    assert_eq!(post.published_at, None);
    assert_eq!(post.content, document);

    Ok(())
}

#[laravel::test]
async fn publishingWithoutADateGoesLiveNowAndAFutureDateSchedules(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({ "title": "Now", "status": "published" }))
        .await
        .assert_redirect();
    app.post("/admin/posts")
        .acting_as(&user)
        .json(json!({ "title": "Later", "status": "published", "published_at": "2999-01-01T09:00:00Z" }))
        .await
        .assert_redirect();

    let now = Post::query()
        .filter(Post::slug.eq("now"))
        .first()
        .await?
        .expect("post exists");
    assert_eq!(now.status, PostStatus::Published);
    assert!(now.isPubliclyVisible());

    let later = Post::query()
        .filter(Post::slug.eq("later"))
        .first()
        .await?
        .expect("post exists");
    assert_eq!(later.status, PostStatus::Scheduled);
    assert!(!later.isPubliclyVisible());

    Ok(())
}

#[laravel::test]
async fn aLivePostKeepsItsSlugAndRedirectsWhenItChanges(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory()
        .published()
        .state(|p, _| p.slug("original"))
        .create()
        .await?;

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({ "title": "A new title", "status": "published" }))
        .await
        .assert_redirect();
    assert_eq!(post.fresh().await?.expect("post exists").slug, "original");

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({ "title": "A new title", "slug": "renamed", "status": "published" }))
        .await
        .assert_redirect();

    let post = post.fresh().await?.expect("post exists");
    assert_eq!(post.slug, "renamed");

    let redirect = Redirect::query()
        .filter(Redirect::from_path.eq("/blog/original"))
        .first()
        .await?
        .expect("old URL redirects");
    assert_eq!(redirect.to_path, "/blog/renamed");

    Ok(())
}

#[laravel::test]
async fn theSlugMustBeUnique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Post::factory().state(|p, _| p.slug("taken")).create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({ "title": "Mine", "slug": "taken", "status": "draft" }))
        .await
        .assert_invalid(&["slug"]);

    Ok(())
}

#[laravel::test]
async fn previewShowsDraftsHiddenFromRobots(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.get(format!("/admin/posts/{}/preview", post.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("blog/Show")
        .equals("post.is_preview", true);

    app.get(format!("/admin/posts/{}/preview", post.id))
        .acting_as(&user)
        .await
        .assert_head()
        .has("robots");

    Ok(())
}

#[laravel::test]
async fn theDashboardCountsPostsByStatus(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Post::factory().published().count(2).create().await?;
    Post::factory().scheduled().create().await?;
    Post::factory().create().await?;

    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/Dashboard")
        .equals("stats.published", 2)
        .equals("stats.scheduled", 1)
        .equals("stats.drafts", 1);

    Ok(())
}

#[laravel::test]
async fn deletingAPostRemovesIt(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.delete(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/posts");

    assert!(post.fresh().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn clearingTheDateOfAScheduledPostPublishesItNow(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().scheduled().create().await?;

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({ "title": post.title, "status": "published", "published_at": null }))
        .await
        .assert_redirect();

    let post = post.fresh().await?.expect("post exists");
    assert_eq!(post.status, PostStatus::Published);
    assert!(post.isPubliclyVisible());

    Ok(())
}

#[laravel::test]
async fn leavingTheDateOutKeepsTheScheduledTime(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().scheduled().create().await?;

    app.put(format!("/admin/posts/{}", post.id))
        .acting_as(&user)
        .json(json!({ "title": "Renamed", "status": "published" }))
        .await
        .assert_redirect();

    let updated = post.fresh().await?.expect("post exists");
    assert_eq!(updated.status, PostStatus::Scheduled);
    assert_eq!(updated.published_at, post.published_at);

    Ok(())
}
