use std::collections::HashMap;

use super::channel;
use gtk::prelude::{BoxExt as _, OrientableExt as _};
use relm4::{
    ComponentParts, ComponentSender, SimpleComponent,
    prelude::{DynamicIndex, FactoryVecDeque},
};

#[derive(Debug)]
pub struct ChannelList {
    own_id: tsclientlib::ClientId,
    channels: FactoryVecDeque<channel::Channel>,
    channels_by_id: HashMap<tsclientlib::ChannelId, DynamicIndex>,
}

#[derive(Debug)]
pub enum Input {
    AddChannel(tsclientlib::data::Channel),
    AddUser(tsclientlib::data::Client),
    RemoveUser(tsclientlib::ChannelId, tsclientlib::ClientId),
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

        let channels_by_id = HashMap::new();

        let model = ChannelList {
            // TODO this view should be shown only when connected
            own_id: tsclientlib::ClientId(u16::MAX),
            channels,
            channels_by_id,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            Input::AddChannel(ch) => {
                let index = self.channels.guard().push_back(channel::Init {
                    name: ch.name,
                    topic: match ch.topic {
                        None => None,
                        Some(s) if s.is_empty() => None,
                        Some(s) => Some(s),
                    },
                    description: None,
                    nesting_level: 0,
                    clients: vec![],
                });
                self.channels_by_id.insert(ch.id, index);
            }

            Input::AddUser(user) => {
                if let Some(index) = self.channels_by_id.get(&user.channel) {
                    self.channels
                        .send(index.current_index(), channel::Input::AddUser(user));
                }
            }

            Input::RemoveUser(channel_id, user_id) => {
                if let Some(index) = self.channels_by_id.get(&channel_id) {
                    self.channels
                        .send(index.current_index(), channel::Input::RemoveUser(user_id));
                }
            }
        }
    }
}
