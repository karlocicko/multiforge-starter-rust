use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::blog::{Redirect, RedirectData, RedirectStatus};

/// The create and edit redirect form. `normalize_redirect_paths` cleans both paths first.
#[laravel::input]
pub struct RedirectRequest {
    #[validate(required, max_length(2048))]
    from_path: String,
    #[validate(required, max_length(2048), different(from_path))]
    to_path: String,
    status_code: Option<RedirectStatus>,
}

impl ValidatesRequest for RedirectRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let mut unique = Rule::unique(Redirect::from_path);

        if let Some(id) = request.route("redirect").and_then(|id| id.parse::<u64>().ok()) {
            unique = unique.ignore(id);
        }

        Ok(rules.field("from_path", [unique]))
    }
}

impl From<RedirectRequest> for RedirectData {
    fn from(request: RedirectRequest) -> Self {
        RedirectData {
            from_path: request.from_path,
            to_path: request.to_path,
            status: request.status_code.unwrap_or(RedirectStatus::MovedPermanently),
        }
    }
}
