use laravel::auth::Authenticated;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::accounts::User;
use crate::blog::AuthorPolicy;
use crate::blog::actions::authors;
use crate::http::requests::admin::AuthorRequest;
use crate::http::toast;
use crate::http::viewModels::admin::{AuthorIndexPage, AuthorRow, SearchFilters};

pub async fn index(viewer: Authenticated<User>, Query(filters): Query<SearchFilters>) -> laravel::Result<Page> {
    let authors = User::query()
        .with_count(User::posts)
        .filter(
            filters
                .term()
                .map(|term| User::name.contains(term) | User::email.contains(term) | User::slug.contains(term)),
        )
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .paginate(20)
        .await?
        .appends(&filters)
        .map(|author| AuthorRow::new(author, &viewer));

    Ok(inertia::render(
        "admin/authors/Index",
        AuthorIndexPage { authors, filters },
    ))
}

pub async fn store(Valid(form): Valid<AuthorRequest>) -> laravel::Result<Redirect> {
    let (data, password) = form.intoParts();
    let password = password.or_abort(422)?;

    authors::createAuthor(data, &password).await?;

    toast::success("Author created.")?;

    Ok(redirect!(index))
}

pub async fn update(user: User, Valid(form): Valid<AuthorRequest>) -> laravel::Result<Redirect> {
    let (data, password) = form.intoParts();

    authors::updateAuthor(user, data, password.as_ref()).await?;

    toast::success("Author updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(viewer: Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    viewer.authorize(AuthorPolicy::delete, &user).await?;

    authors::deleteAuthor(user).await?;

    toast::success("Author deleted.")?;

    Ok(redirect!(index))
}
