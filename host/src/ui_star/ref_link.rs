use std::sync::{Arc, Mutex, PoisonError};

use sc_app::App;
use sc_auth::Auth;
use sc_link::{LinkIntent, OPEN_EVENT as LINK_OPEN_EVENT};
// STAR/pay disabled in this fork.
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::ui_voice::VoiceUiController;

#[derive(Clone, Default)]
pub(crate) struct ColdRefLink(Arc<Mutex<Option<(String, Option<String>)>>>);

impl ColdRefLink {
    pub(crate) fn store(&self, slug: String, choice: Option<String>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((slug, choice));
    }

    pub(crate) fn take(&self) -> Option<(String, Option<String>)> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

pub(crate) fn bind(app: &App) -> AbortHandle {
    if let Some((slug, choice)) = app.state::<ColdRefLink>().take() {
        handle_ref_intent(app, slug, choice);
    }
    let app = app.clone();
    let rt = app.runtime().clone();
    let mut events = app.store().bus().subscribe_events();
    rt.spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) if &*event.name == LINK_OPEN_EVENT => {
                    if let Ok(LinkIntent::Ref { slug, choice }) =
                        serde_json::from_value::<LinkIntent>((*event.payload).clone())
                    {
                        handle_ref_intent(&app, slug, choice);
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            }
        }
    })
    .abort_handle()
}

fn handle_ref_intent(_app: &App, _slug: String, _choice: Option<String>) {
    // STAR/pay disabled in this fork.
}
