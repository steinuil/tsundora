use adw::prelude::{ExpanderRowExt as _, PreferencesRowExt as _};
use gtk::prelude::WidgetExt as _;
use relm4::{ComponentParts, ComponentSender, SimpleComponent};

#[derive(Debug)]
pub struct Init {
    channel: tsclientlib::data::Channel,
    clients: Vec<tsclientlib::data::Client>,
}

#[derive(Debug)]
pub struct Channel {
    channel: tsclientlib::data::Channel,
    icon: Option<gdk::Texture>,
    clients: Vec<tsclientlib::data::Client>,
}

#[relm4::component(pub)]
impl SimpleComponent for Channel {
    type Init = Channel;
    type Input = ();
    type Output = ();

    view! {
        adw::PreferencesGroup {
            adw::ExpanderRow {
                #[watch]
                set_title: &model.channel.name,

                add_prefix = &adw::Avatar::new(40, None, true) {
                    #[watch]
                    set_text: Some(&model.channel.name),
                    #[watch]
                    set_custom_image: model.icon.as_ref(),
                },

                add_suffix = &gtk::Button::with_label("Join") {
                    set_valign: gtk::Align::Center,
                },
            }
        }
    }

    fn init(
        ch: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = ch;

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }
}
