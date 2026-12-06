use crate::blog::Redirect;

pub async fn delete(redirect: Redirect) -> laravel::Result<()> {
    redirect.delete().await
}
