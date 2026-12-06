use app::accounts::User;
use app::blog::{Category, Post};
use laravel::testing::prelude::*;

#[laravel::test]
async fn theIndexListsOnlyPublicPostsNewestFirst(app: Application) -> laravel::Result<()> {
    let older = Post::factory()
        .published()
        .state(|p, _| p.published_at(laravel::now() - 2.days()))
        .create()
        .await?;
    let newer = Post::factory().published().create().await?;
    Post::factory().create().await?;
    Post::factory().scheduled().create().await?;

    app.get("/blog")
        .await
        .assert_inertia()
        .component("blog/Index")
        .equals("posts.total", 2)
        .equals("posts.data.0.slug", newer.slug.as_str())
        .equals("posts.data.1.slug", older.slug.as_str());

    Ok(())
}

#[laravel::test]
async fn aPublicPostRendersWithSeoAndDraftsAreNotFound(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;
    let draft = Post::factory().create().await?;

    app.get(format!("/blog/{}", post.slug))
        .await
        .assert_inertia()
        .component("blog/Show")
        .equals("post.title", post.title.as_str())
        .equals("post.is_preview", false);

    app.get(format!("/blog/{}", post.slug))
        .await
        .assert_head()
        .meta("og:type", "article")
        .schema("BlogPosting")
        .missing("robots");

    app.get(format!("/blog/{}", draft.slug)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn categoryAndAuthorArchivesListTheirPublicPosts(app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    let author = User::factory()
        .state(|u, _| u.slug(Some("jane".to_owned())))
        .create()
        .await?;
    Post::factory()
        .published()
        .for_(Post::category, &category)
        .for_(Post::author, &author)
        .create()
        .await?;
    Post::factory().published().create().await?;

    app.get(format!("/blog/category/{}", category.slug))
        .await
        .assert_inertia()
        .component("blog/Category")
        .equals("posts.total", 1);

    app.get("/blog/authors/jane")
        .await
        .assert_inertia()
        .component("blog/Author")
        .equals("author.slug", "jane")
        .equals("posts.total", 1);

    Ok(())
}

#[laravel::test]
async fn authorsWithoutPublicPostsAreNotFound(app: Application) -> laravel::Result<()> {
    let author = User::factory()
        .state(|u, _| u.slug(Some("quiet".to_owned())))
        .create()
        .await?;
    Post::factory().for_(Post::author, &author).create().await?;

    app.get("/blog/authors/quiet").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn aNewPostShowsUpDespiteTheCache(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/blog").await.assert_inertia().equals("posts.total", 0);

    app.post("/admin/posts")
        .acting_as(&user)
        .json(serde_json::json!({ "title": "Fresh", "status": "published" }))
        .await
        .assert_redirect();

    app.get("/blog").await.assert_inertia().equals("posts.total", 1);

    Ok(())
}

#[laravel::test]
async fn robotsAndSitemapListThePublicPages(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;
    let draft = Post::factory().create().await?;
    let hidden = Post::factory()
        .published()
        .state(|p, _| p.noindex(true))
        .create()
        .await?;

    let robots = app.get("/robots.txt").await;
    robots.assert_ok();
    assert!(robots.text().contains("Disallow: /admin"));
    assert!(robots.text().contains("/sitemap.xml"));

    let sitemap = app.get("/sitemap.xml").await;
    sitemap.assert_ok();
    assert!(sitemap.text().contains(&format!("/blog/{}</loc>", post.slug)));
    assert!(!sitemap.text().contains(&format!("/blog/{}</loc>", draft.slug)));
    assert!(!sitemap.text().contains(&format!("/blog/{}</loc>", hidden.slug)));

    Ok(())
}

#[laravel::test]
async fn pagesPastTheLastPageAreNotFound(app: Application) -> laravel::Result<()> {
    Post::factory().published().create().await?;

    app.get("/blog?page=1").await.assert_ok();
    app.get("/blog?page=7").await.assert_not_found();

    Ok(())
}
