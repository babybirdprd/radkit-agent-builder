use dioxus::prelude::*;
use ui::home::Home;

#[cfg(feature = "server")]
mod agent;
#[cfg(feature = "server")]
mod server_state;

fn main() {
    #[cfg(feature = "server")]
    {
        server_state::load_config();
    }

    dioxus::launch(Home);
}
