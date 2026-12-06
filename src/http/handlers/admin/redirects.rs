use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::blog;
use crate::blog::actions::redirects;
use crate::http::requests::admin::RedirectRequest;
use crate::http::toast;
use crate::http::viewModels::admin::{RedirectEditPage, RedirectIndexPage, RedirectRow, SearchFilters};

pub async fn index(Query(filters): Query<SearchFilters>) -> laravel::Result<Page> {
    let redirects = blog::Redirect::query()
        .filter(
            filters
                .term()
                .map(|term| blog::Redirect::from_path.contains(term) | blog::Redirect::to_path.contains(term)),
        )
        .order_by(blog::Redirect::created_at.desc())
        .order_by(blog::Redirect::id.desc())
        .paginate(20)
        .await?
        .appends(&filters)
        .map(RedirectRow::from);

    Ok(inertia::render(
        "admin/redirects/Index",
        RedirectIndexPage { redirects, filters },
    ))
}

pub async fn store(Valid(form): Valid<RedirectRequest>) -> laravel::Result<Redirect> {
    redirects::createRedirect(form.into()).await?;

    toast::success("Redirect created.")?;

    Ok(redirect!(index))
}

pub async fn edit(redirect: blog::Redirect) -> Page {
    inertia::render(
        "admin/redirects/Edit",
        RedirectEditPage {
            redirect: redirect.into(),
        },
    )
}

pub async fn update(redirect: blog::Redirect, Valid(form): Valid<RedirectRequest>) -> laravel::Result<Redirect> {
    redirects::updateRedirect(redirect, form.into()).await?;

    toast::success("Redirect updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(redirect: blog::Redirect) -> laravel::Result<Redirect> {
    redirects::deleteRedirect(redirect).await?;

    toast::success("Redirect deleted.")?;

    Ok(redirect!(index))
}
