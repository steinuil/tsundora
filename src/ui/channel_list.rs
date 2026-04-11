use super::channel;
use gtk::prelude::{BoxExt as _, OrientableExt as _};
use relm4::{ComponentParts, ComponentSender, SimpleComponent, prelude::FactoryVecDeque};

#[derive(Debug)]
pub struct ChannelList {
    channels: FactoryVecDeque<channel::Channel>,
}

#[derive(Debug)]
pub enum Input {
    AddChannel(tsclientlib::data::Channel),
}

relm4::new_action_group!(pub ChannelActionGroup, "channel");
relm4::new_stateless_action!(PlaceholderAction, ChannelActionGroup, "placeholder");

#[relm4::component(pub)]
impl SimpleComponent for ChannelList {
    type Init = ();
    type Input = Input;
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
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let channels = FactoryVecDeque::builder()
            .launch(gtk::Box::new(gtk::Orientation::Vertical, 12))
            .detach();

        let model = ChannelList { channels };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        match message {
            Input::AddChannel(ch) => {
                self.channels.guard().push_back(channel::Init {
                    name: ch.name,
                    topic: ch.topic,
                    description: None,
                    nesting_level: 0,
                    clients: vec![],
                });
            }
        }
    }
}
