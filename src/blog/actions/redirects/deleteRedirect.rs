use crate::blog::Redirect;

pub async fn deleteRedirect(redirect: Redirect) -> laravel::Result<()> {
    redirect.delete().await
}
