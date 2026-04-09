use futures::StreamExt as _;
use gio::prelude::ApplicationExt;
use glib_drain::GlibDrain;
use slog::Drain as _;
use tsclientlib::{Connection, Identity, StreamItem};

mod glib_drain;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let logger = {
        let drain = GlibDrain::new("tsclientlib");
        let drain = slog_async::Async::new(drain).build().fuse();
        slog::Logger::root(drain, slog::o!())
    };

    let identity = Identity::create();

    let tsclientlib_logger = logger.new(slog::o!());

    let mut conn = Connection::build("localhost:9987")
        .name("steen-dev")
        .channel("Default Channel")
        .identity(identity)
        .logger(tsclientlib_logger)
        .connect()?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_time()
        .enable_io()
        .build()?;

    runtime.spawn(async move {
        loop {
            let next_event = conn.events().next().await;

            match next_event {
                Some(Ok(StreamItem::BookEvents(ev))) => {
                    // println!("State {:#?}", conn.get_state().unwrap());
                    // println!("BookEvents {:#?}", ev);
                }
                Some(Ok(ev)) => {
                    // glib::g_message!("Tsundora", "{:?}", ev);
                }
                Some(Err(e)) => {
                    glib::g_warning!("Tsundora", "Error {:?}", e);
                    break;
                }
                None => break,
            }
        }
    });

    let app = relm4::main_adw_application();
    app.set_application_id(Some("work.neets.Tsundora"));

    let app = relm4::RelmApp::from_app(app);

    app.run::<ui::Model>(());

    Ok(())
}
