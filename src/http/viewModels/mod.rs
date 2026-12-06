//! Typed Inertia props: what each page receives, shaped for that page and nothing more.
//!
//! Each struct here has a matching `type Props` in the page under `resources/js/pages`.

pub mod admin;
pub mod blog;

use laravel::pagination::Paginator;

/// Maps every item of a page with an async function, keeping the page's links and totals.
pub async fn mapPage<T, U>(
    page: Paginator<T>,
    map: impl AsyncFn(&T) -> laravel::Result<U>,
) -> laravel::Result<Paginator<U>> {
    let mut mapped = Vec::with_capacity(page.items().len());

    for item in page.items() {
        mapped.push(map(item).await?);
    }

    let mut mapped = mapped.into_iter();

    Ok(page.map(|_| mapped.next().expect("one mapped value per item")))
}
