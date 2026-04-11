use std::collections::HashMap;

use super::user;
use adw::prelude::{ExpanderRowExt as _, PreferencesRowExt as _};
use gtk::prelude::{BoxExt as _, ButtonExt as _, OrientableExt as _, WidgetExt as _};
use relm4::{
    FactorySender, RelmWidgetExt as _,
    prelude::{DynamicIndex, FactoryComponent, FactoryVecDeque},
};

#[derive(Debug)]
pub struct Init {
    pub name: String,
    pub topic: Option<String>,
    pub description: Option<String>,
    pub nesting_level: u16,
    pub clients: Vec<user::Init>,
}

#[derive(Debug)]
pub struct Channel {
    name: String,
    topic: Option<String>,
    description: Option<String>,
    is_current: bool,
    icon: Option<gdk::Texture>,
    nesting_level: u16,
    clients: FactoryVecDeque<user::User>,
    clients_by_id: HashMap<tsclientlib::ClientId, DynamicIndex>,
}

#[derive(Debug)]
pub enum Input {
    ToggleJoinLeave,
    AddUser(tsclientlib::data::Client),
    RemoveUser(tsclientlib::ClientId),
}

relm4::new_action_group!(pub ChannelActionGroup, "channel");
relm4::new_stateless_action!(PlaceholderAction, ChannelActionGroup, "placeholder");

#[relm4::factory(pub)]
impl FactoryComponent for Channel {
    type Init = Init;
    type Input = Input;
    type Output = ();
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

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
        #[root]
        adw::PreferencesGroup {
            #[watch]
            set_margin_end: (self.nesting_level * 20) as i32,

            #[name(expander)]
            adw::ExpanderRow {
                #[watch]
                set_title: &self.name,

                #[watch]
                set_subtitle: &format!("{} users", self.clients.len()),

                add_prefix = &adw::Avatar::new(40, None, true) {
                    #[watch]
                    set_text: Some(&self.name),

                    #[watch]
                    set_custom_image: self.icon.as_ref(),

                    add_css_class: "user-avatar",

                    #[watch]
                    set_class_active[self.is_current]: "speaking",

                    set_valign: gtk::Align::Center,
                },

                add_suffix = &gtk::MenuButton {
                    set_tooltip_text: Some("Channel Menu"),
                    set_icon_name: "view-more-symbolic",
                    add_css_class: "flat",
                    set_menu_model: Some(&channel_menu),
                    set_valign: gtk::Align::Center,
                },

                add_suffix = &gtk::Button {
                    set_valign: gtk::Align::Center,
                    connect_clicked => Input::ToggleJoinLeave,

                    #[watch]
                    set_class_active[self.is_current]: "destructive-action",

                    adw::ButtonContent {
                        #[watch]
                        set_icon_name: if self.is_current {
                            "application-exit-symbolic"
                        } else {
                            "audio-input-microphone-symbolic"
                        },
                        #[watch]
                        set_label: if self.is_current { "Leave" } else { "Join" },
                    }
                },

                add_row = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_margin_all: 10,
                    set_spacing: 10,

                    gtk::Label {
                        #[watch]
                        set_label?: &self.topic,
                        #[watch]
                        set_visible: self.topic.is_some(),
                        add_css_class: "heading",
                        set_wrap: true,
                        set_wrap_mode: gdk::pango::WrapMode::WordChar,
                        set_xalign: 0.0,
                    },

                    gtk::Label {
                        #[watch]
                        set_label?: &self.description,
                        #[watch]
                        set_visible: self.description.is_some(),
                        add_css_class: "body",
                        set_wrap: true,
                        set_wrap_mode: gdk::pango::WrapMode::WordChar,
                        set_xalign: 0.0,
                    },

                    self.clients.widget() -> &adw::PreferencesGroup { },

                    adw::PreferencesGroup {
                        #[watch]
                        set_visible: self.clients.is_empty(),

                        adw::ActionRow {
                            set_title: "No users",
                        },
                    },
                }
            }
        }
    }

    fn init_model(init: Self::Init, _index: &Self::Index, _sender: FactorySender<Self>) -> Self {
        let mut clients = FactoryVecDeque::builder()
            .launch(adw::PreferencesGroup::new())
            .detach();

        clients.extend(init.clients);

        Channel {
            name: init.name,
            topic: init.topic,
            description: init.description,
            icon: None,
            is_current: false,
            nesting_level: init.nesting_level,
            clients,
            clients_by_id: HashMap::new(),
        }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut ChannelWidgets,
        message: Self::Input,
        sender: FactorySender<Self>,
    ) {
        match message {
            Input::ToggleJoinLeave => {
                self.is_current = !self.is_current;

                if self.is_current {
                    widgets.expander.set_expanded(true);
                }
            }

            Input::AddUser(user) => {
                let index = self.clients.guard().push_back(user::Init {
                    name: user.name,
                    is_speaking: false,
                });

                self.clients_by_id.insert(user.id, index);
            }

            Input::RemoveUser(user_id) => {
                if let Some(index) = self.clients_by_id.remove(&user_id) {
                    self.clients.guard().remove(index.current_index());
                }
            }
        }

        self.update_view(widgets, sender);
    }
}
