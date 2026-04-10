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

    let mut conn = Connection::build("localhost:9987")
        .name("steen-dev")
        .channel("Default Channel")
        .identity(identity)
        .logger(logger)
        .connect()?;

    let broker = Box::leak(Box::new(relm4::MessageBroker::new()));

    let sender = broker.sender();

    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .enable_io()
            .build()
            .expect("failed to initialize tokio runtime");

        runtime.spawn(async move {
            loop {
                let next_event = conn.events().next().await;

                match next_event {
                    Some(Ok(StreamItem::BookEvents(ev))) => {
                        for ev in &ev {
                            match ev {
                                tsclientlib::events::Event::PropertyAdded {
                                    id: tsclientlib::events::PropertyId::Server,
                                    invoker: _,
                                    extra: _,
                                } => {
                                    sender.send(ui::Input::Placeholder);
                                }
                                _ => {}
                            }
                        }
                        glib::g_message!("Tsundora", "{:?}", ev);

                        // println!("State {:#?}", conn.get_state().unwrap());
                        // println!("BookEvents {:#?}", ev);
                    }
                    Some(Ok(_ev)) => {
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
    });

    let app = relm4::main_adw_application();
    app.set_application_id(Some("work.neets.Tsundora"));

    let app = relm4::RelmApp::from_app(app).with_broker(broker);

    app.run::<ui::Model>(());

    Ok(())
}
