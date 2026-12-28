use sc_api::Api;
use sc_app::{App, Builder};
use sc_recap::{RecapDeps, RecapHandle};
use tokio::task::AbortHandle;

pub fn register(app: &mut Builder, api: Api) -> RecapHandle {
    sc_recap::register(app, RecapDeps { api })
}

pub fn bind(app: &App) -> AbortHandle {
    sc_recap::bind(app);
    // STAR/pay disabled in this fork: no recap->pay window sync.
    app.runtime().spawn(async {}).abort_handle()
}
