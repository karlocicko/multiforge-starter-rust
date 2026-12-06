use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::accounts::User;
use crate::blog::actions;
use crate::blog::{Category, Post};
use crate::http::handlers::blog::applyPostSeo;
use crate::http::requests::admin::PostRequest;
use crate::http::toast;
use crate::http::viewModels::admin::{
    PostFilters, PostForm, PostFormPage, PostIndexPage, PostRow, PostSort, SortDirection, StatusOption,
};
use crate::http::viewModels::blog::{AuthorSummary, BlogPostPage, CategorySummary, PostCard, PostDetail};
use crate::http::viewModels::mapPage;

pub async fn index(Query(filters): Query<PostFilters>) -> laravel::Result<Page> {
    let query = Post::query()
        .with(PostCard::relations())
        .filter(filters.term().map(|term| Post::title.contains(term)))
        .filter(filters.status.map(|status| Post::status.eq(status)))
        .filter(filters.category_id.map(|id| Post::category_id.eq(id)));

    let query = match (filters.sort, filters.direction) {
        (PostSort::UpdatedAt, SortDirection::Asc) => query.order_by(Post::updated_at.asc()),
        (PostSort::UpdatedAt, SortDirection::Desc) => query.order_by(Post::updated_at.desc()),
        (PostSort::PublishedAt, SortDirection::Asc) => query.order_by(Post::published_at.asc()),
        (PostSort::PublishedAt, SortDirection::Desc) => query.order_by(Post::published_at.desc()),
    };

    let page = query.order_by(Post::id.desc()).paginate(15).await?.appends(&filters);

    Ok(inertia::render(
        "admin/posts/Index",
        PostIndexPage {
            posts: mapPage(page, PostRow::new).await?,
            filters,
            categories: categoryOptions().await?,
            statuses: StatusOption::all(),
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "admin/posts/Form",
        PostFormPage {
            post: None,
            categories: categoryOptions().await?,
            authors: authorOptions().await?,
            statuses: StatusOption::all(),
        },
    ))
}

pub async fn store(editor: Authenticated<User>, Valid(form): Valid<PostRequest>) -> laravel::Result<Redirect> {
    let post = actions::posts::createPost(&editor, form.into()).await?;

    toast::success("Post created.")?;

    Ok(redirect!(edit, post.id))
}

pub async fn edit(mut post: Post) -> laravel::Result<Page> {
    head::merge(Head::new().title(format!("Edit {}", post.title)));
    post.load((Post::featured_image, Post::og_image)).await?;

    Ok(inertia::render(
        "admin/posts/Form",
        PostFormPage {
            post: Some(PostForm::new(post).await?),
            categories: categoryOptions().await?,
            authors: authorOptions().await?,
            statuses: StatusOption::all(),
        },
    ))
}

pub async fn update(post: Post, Valid(form): Valid<PostRequest>) -> laravel::Result<Redirect> {
    let post = actions::posts::updatePost(post, form.into()).await?;

    toast::success("Post updated.")?;

    Ok(redirect!(edit, post.id))
}

pub async fn destroy(post: Post) -> laravel::Result<Redirect> {
    actions::posts::deletePost(post).await?;

    toast::success("Post deleted.")?;

    Ok(redirect!(index))
}

/// Shows any post, public or not, the way readers will see it, hidden from search engines.
pub async fn preview(mut post: Post) -> laravel::Result<Page> {
    post.load((Post::author, Post::category, Post::featured_image, Post::og_image))
        .await?;
    applyPostSeo(&post, true).await?;

    Ok(inertia::render(
        "blog/Show",
        BlogPostPage {
            post: PostDetail::new(&post, true).await?,
        },
    ))
}

async fn categoryOptions() -> laravel::Result<Vec<CategorySummary>> {
    let categories = Category::query().order_by(Category::name.asc()).get().await?;

    Ok(categories.iter().map(CategorySummary::from).collect())
}

async fn authorOptions() -> laravel::Result<Vec<AuthorSummary>> {
    let authors = User::query().order_by(User::name.asc()).get().await?;

    Ok(authors.iter().map(AuthorSummary::from).collect())
}
