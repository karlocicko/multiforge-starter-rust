use app::accounts::User;
use app::blog::{Category, Post};
use app::http::handlers::admin::categories;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guestsCannotSeeCategories(app: Application) -> laravel::Result<()> {
    app.get("/admin/categories").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn theIndexListsAndSearchesCategoriesWithPostCounts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let news = Category::factory().state(|c, _| c.name("News")).create().await?;
    Category::factory().state(|c, _| c.name("Guides")).create().await?;
    Post::factory().count(2).for_(Post::category, &news).create().await?;

    app.get("/admin/categories?search=new")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/categories/Index")
        .equals("filters.search", "new")
        .equals("categories.total", 1)
        .equals("categories.data.0.name", "News")
        .equals("categories.data.0.posts_count", 2);

    Ok(())
}

#[laravel::test]
async fn storingGeneratesAUniqueSlugFromTheName(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Category::factory()
        .state(|c, _| c.slug("product-news"))
        .create()
        .await?;

    app.post("/admin/categories")
        .acting_as(&user)
        .form([("name", "Product News"), ("slug", "")])
        .await
        .assert_redirect_to(route!(categories::index)?);

    let created = Category::query()
        .filter(Category::name.eq("Product News"))
        .first()
        .await?
        .expect("category was created");

    assert_eq!(created.slug, "product-news-1");

    Ok(())
}

#[laravel::test]
async fn theSlugMustBeUniqueExceptForTheEditedCategory(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let taken = Category::factory().state(|c, _| c.slug("taken")).create().await?;
    let category = Category::factory().state(|c, _| c.slug("mine")).create().await?;

    app.put(format!("/admin/categories/{}", category.id))
        .acting_as(&user)
        .from("/admin/categories")
        .form([("name", "Mine"), ("slug", taken.slug.as_str())])
        .await
        .assert_redirect_back_with_errors(&["slug"]);

    app.put(format!("/admin/categories/{}", category.id))
        .acting_as(&user)
        .form([("name", "Renamed"), ("slug", "mine")])
        .await
        .assert_redirect_to(route!(categories::index)?);

    let category = category.fresh().await?.expect("category exists");
    assert_eq!(category.name, "Renamed");
    assert_eq!(category.slug, "mine");

    Ok(())
}

#[laravel::test]
async fn deletingACategoryKeepsItsPosts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;
    let post = Post::factory().for_(Post::category, &category).create().await?;

    app.delete(format!("/admin/categories/{}", category.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(categories::index)?);

    assert!(category.fresh().await?.is_none());
    let post = post.fresh().await?.expect("post is kept");
    assert_eq!(post.category_id, None);

    Ok(())
}
