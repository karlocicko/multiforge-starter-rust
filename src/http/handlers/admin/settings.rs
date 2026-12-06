use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::requests::admin::SettingsRequest;
use crate::http::toast;
use crate::http::viewModels::admin::SettingsEditPage;
use crate::site::{SiteSettings, actions};

pub async fn edit() -> laravel::Result<Page> {
    Ok(inertia::render(
        "admin/settings/Edit",
        SettingsEditPage::new(SiteSettings::load().await?).await?,
    ))
}

pub async fn update(Valid(form): Valid<SettingsRequest>) -> laravel::Result<Redirect> {
    actions::updateSettings(form.into()).await?;

    toast::success("Settings saved.")?;

    Ok(redirect!(edit))
}
