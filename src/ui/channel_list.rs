use super::{channel, user};
use adw::prelude::{ActionRowExt as _, ExpanderRowExt as _, PreferencesRowExt as _};
use gtk::prelude::{BoxExt as _, OrientableExt as _, WidgetExt as _};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, RelmWidgetExt as _,
    SimpleComponent, component::Connector, prelude::FactoryVecDeque,
};

#[derive(Debug)]
pub struct ChannelList {
    channels: FactoryVecDeque<channel::Channel>,
}

relm4::new_action_group!(pub ChannelActionGroup, "channel");
relm4::new_stateless_action!(PlaceholderAction, ChannelActionGroup, "placeholder");

#[relm4::component(pub)]
impl SimpleComponent for ChannelList {
    type Init = ();
    type Input = ();
    type Output = ();

    menu! {
        channel_menu: {
            section! {
                "Channel Info" => PlaceholderAction,
                "Open File Browser" => PlaceholderAction,
            },
            section! {
                "Create Sub-Channel..." => PlaceholderAction,
                "Edit Channel..." => PlaceholderAction,
                "Delete channel" => PlaceholderAction,
            },
        }
    }

    view! {
        adw::Clamp {
            set_maximum_size: 600,

            model.channels.widget() -> &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,
            },
        }
    }

    fn init(
        (): Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut channels = FactoryVecDeque::builder()
            .launch(gtk::Box::new(gtk::Orientation::Vertical, 12))
            .detach();

        channels.guard().push_back(channel::Init {
            name: "Default Channel".to_string(),
            topic: Some("Channel topic".to_string()),
            description: Some("This is the default channel the default channel the default channel the default channel the default channel".to_string()),
            nesting_level: 0,
            clients: vec![
                user::Init {
                    name: "Alice".to_string(),
                    is_speaking: false,
                },
                user::Init {
                    name: "Bob".to_string(),
                    is_speaking: true,
                },
                user::Init {
                    name: "Carl".to_string(),
                    is_speaking: false,
                },
            ],
        });

        channels.guard().push_back(channel::Init {
            name: "Test Channel".to_string(),
            topic: Some("Channel topic".to_string()),
            description: Some("This is the default channel the default channel the default channel the default channel the default channel".to_string()),
            nesting_level: 0,
            clients: vec![
                user::Init {
                    name: "Alice".to_string(),
                    is_speaking: false,
                },
                user::Init {
                    name: "Bob".to_string(),
                    is_speaking: true,
                },
                user::Init {
                    name: "Carl".to_string(),
                    is_speaking: false,
                },
            ],
        });

        let model = ChannelList { channels };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {}
}
