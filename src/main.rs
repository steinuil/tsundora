use gio::prelude::ApplicationExt;

mod ui;

fn main() {
    let app = relm4::main_adw_application();
    app.set_application_id(Some("work.neets.Tsundora"));

    let app = relm4::RelmApp::from_app(app);

    app.run::<ui::Model>(());
}
