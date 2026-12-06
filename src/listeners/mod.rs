use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

#[listener]
pub async fn handleExample(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}
