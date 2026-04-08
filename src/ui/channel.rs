use adw::prelude::{ExpanderRowExt as _, PreferencesRowExt as _};
use gtk::prelude::{BoxExt as _, ButtonExt as _, OrientableExt as _, WidgetExt as _};
use relm4::{ComponentParts, ComponentSender, RelmWidgetExt as _, SimpleComponent};

#[derive(Debug)]
pub struct Init {
    pub name: String,
    pub topic: Option<String>,
    pub description: Option<String>,
    pub client_count: usize,
    pub nesting_level: u16,
}

#[derive(Debug)]
pub struct Channel {
    name: String,
    topic: Option<String>,
    description: Option<String>,
    is_current: bool,
    icon: Option<gdk::Texture>,
    client_count: usize,
    nesting_level: u16,
}

#[derive(Debug)]
pub enum Input {
    ToggleJoinLeave,
}

relm4::new_action_group!(pub ChannelActionGroup, "channel");
relm4::new_stateless_action!(PlaceholderAction, ChannelActionGroup, "placeholder");

#[relm4::component(pub)]
impl SimpleComponent for Channel {
    type Init = Init;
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
        adw::PreferencesGroup {
            set_margin_end: (channel.nesting_level * 20) as i32,

            adw::ExpanderRow {
                #[watch]
                set_title: &channel.name,

                #[watch]
                set_subtitle: &format!("{} users", channel.client_count),

                add_prefix = &adw::Avatar::new(40, None, true) {
                    #[watch]
                    set_text: Some(&channel.name),

                    #[watch]
                    set_custom_image: channel.icon.as_ref(),

                    add_css_class: "user-avatar",

                    #[watch]
                    add_css_class?: if channel.is_current { Some("speaking") } else { None },
                    #[watch]
                    remove_css_class?: if channel.is_current { None } else { Some("speaking") },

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
                    add_css_class?: if channel.is_current { Some("destructive-action") } else { None },
                    #[watch]
                    remove_css_class?: if channel.is_current { None } else { Some("destructive-action") },

                    adw::ButtonContent {
                        #[watch]
                        set_icon_name: if channel.is_current {
                            "application-exit-symbolic"
                        } else {
                            "audio-input-microphone-symbolic"
                        },
                        #[watch]
                        set_label: if channel.is_current { "Leave" } else { "Join" },
                    }
                },

                add_row = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_margin_all: 10,
                    set_spacing: 10,

                    gtk::Label {
                        #[watch]
                        set_label?: &channel.topic,
                        #[watch]
                        set_visible: channel.topic.is_some(),
                        add_css_class: "heading",
                        set_wrap: true,
                        set_wrap_mode: gdk::pango::WrapMode::WordChar,
                        set_xalign: 0.0,
                    },

                    gtk::Label {
                        #[watch]
                        set_label?: &channel.description,
                        #[watch]
                        set_visible: channel.description.is_some(),
                        add_css_class: "body",
                        set_wrap: true,
                        set_wrap_mode: gdk::pango::WrapMode::WordChar,
                        set_xalign: 0.0,
                    },

                    #[name = "users"]
                    adw::PreferencesGroup {

                    },
                }
            }
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let channel = Channel {
            name: init.name,
            topic: init.topic,
            description: init.description,
            icon: None,
            is_current: false,
            client_count: init.client_count,
            nesting_level: init.nesting_level,
        };

        let widgets = view_output!();

        ComponentParts {
            model: channel,
            widgets,
        }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        match message {
            Input::ToggleJoinLeave => {
                self.is_current = !self.is_current;

                // if self.is_current {
                //     self.join_leave_button.add_css_class("destructive-action");
                // } else {
                //     self.join_leave_button
                //         .remove_css_class("destructive-action");
                // }
            }
        }
    }
}
