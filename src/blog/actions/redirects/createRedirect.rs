use laravel::model::create;

use crate::blog::{Redirect, RedirectData};

pub async fn createRedirect(data: RedirectData) -> laravel::Result<Redirect> {
    create!(Redirect {
        from_path: data.from_path,
        to_path: data.to_path,
        status_code: data.status.code(),
    })
    .await
}
