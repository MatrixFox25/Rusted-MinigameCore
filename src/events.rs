//! Event listeners. Pattern: one `EventHandler<E>` struct per event, registered in `register`.
//! Read the event with `event.get()`, change it with `event.update(..)` / `event.set(..)`;
//! set `cancelled = true` to cancel when supported.

use pumpkin_plugin_api::{
    Context, Server,
    common::NamedColor,
    events::{EventHandler, EventPriority, EventRef, PlayerJoinEvent},
    text::TextComponent,
};

pub fn register(context: &Context) {
    // `blocking = true` lets the handler modify/cancel the event before the server acts on it.
    // With `false`, `set`/`update` return an error.
    context.register_event_handler::<PlayerJoinEvent, _>(
        WelcomeOnJoin,
        EventPriority::Normal,
        true,
    );
}

struct WelcomeOnJoin;

impl EventHandler<PlayerJoinEvent> for WelcomeOnJoin {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let result = event.update(|join| {
            let name = join.player.get_name();
            join.join_message = TextComponent::text(&format!("{name} joined the game"))
                .color_named(NamedColor::Yellow);
        });
        if let Err(error) = result {
            tracing::warn!("could not set the join message: {error}");
        }
    }
}
