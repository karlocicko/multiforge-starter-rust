use std::collections::HashSet;

use laravel::db;
use laravel::model::create;

use crate::blog::Redirect;

/// Points `from_path` at `to_path` after a slug change, without creating loops.
///
/// Any redirect that started at the new path is removed, since that path now serves content.
pub async fn syncSlugRedirect(fromPath: &str, toPath: &str) -> laravel::Result<Option<Redirect>> {
    let from = Redirect::normalizePath(fromPath);
    let to = Redirect::normalizePath(toPath);

    if from == to || wouldCreateLoop(&from, &to).await? {
        return Ok(None);
    }

    let redirect = db::transaction(async |_| {
        Redirect::query().filter(Redirect::from_path.eq(&to)).delete().await?;

        Redirect::update_or_create(
            Redirect::from_path.eq(&from),
            create!(Redirect {
                to_path: &to,
                status_code: 301_i16,
                ..
            }),
        )
        .await
    })
    .await?;

    Ok(Some(redirect))
}

/// Follows the redirect chain from `to` and reports whether it leads back to `from`.
async fn wouldCreateLoop(from: &str, to: &str) -> laravel::Result<bool> {
    let mut visited = HashSet::from([from.to_owned()]);
    let mut current = Some(to.to_owned());

    while let Some(path) = current {
        if !visited.insert(path.clone()) {
            return Ok(true);
        }

        current = Redirect::query()
            .filter(Redirect::from_path.eq(&path))
            .first()
            .await?
            .map(|redirect| redirect.to_path);
    }

    Ok(false)
}
