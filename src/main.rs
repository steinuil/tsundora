use gio::prelude::ApplicationExt;
use glib_drain::GlibDrain;
use slog::Drain as _;
use tsclientlib::{Connection, Identity};

use crate::teamspeak::Teamspeak;

mod glib_drain;
mod teamspeak;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let logger = Box::leak(Box::new(GlibDrain::new("Tsundora")));
    log::set_logger(logger).expect("failed to initialize logger");
    log::set_max_level(log::LevelFilter::max());

    let broker = Box::leak(Box::new(relm4::MessageBroker::new()));

    let sender = broker.sender();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .enable_io()
            .build()
            .expect("failed to initialize tokio runtime");

        runtime.block_on(async move {
            let drain = GlibDrain::new("tsclientlib");

            let slogger = {
                let drain = slog_async::Async::new(drain).build().fuse();
                slog::Logger::root(drain, slog::o!())
            };

            let identity = Identity::create();

            let conn = Connection::build("localhost:9987")
                .name("steen-dev")
                .channel("Default Channel")
                .identity(identity)
                .logger(slogger);

            Teamspeak::start(conn, sender.clone()).await.unwrap();
        });
    });

    let app = relm4::main_adw_application();
    app.set_application_id(Some("work.neets.Tsundora"));

    let app = relm4::RelmApp::from_app(app).with_broker(broker);

    app.run::<ui::Model>(());

    Ok(())
}
