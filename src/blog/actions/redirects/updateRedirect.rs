use crate::blog::{Redirect, RedirectData};

pub async fn updateRedirect(mut redirect: Redirect, data: RedirectData) -> laravel::Result<Redirect> {
    redirect
        .update()
        .from_path(data.from_path)
        .to_path(data.to_path)
        .status_code(data.status.code())
        .await?;

    Ok(redirect)
}
