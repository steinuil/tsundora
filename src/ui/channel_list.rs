use super::channel;
use adw::prelude::{ActionRowExt as _, ExpanderRowExt as _, PreferencesRowExt as _};
use gtk::prelude::{BoxExt as _, OrientableExt as _, WidgetExt as _};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, RelmWidgetExt as _,
    SimpleComponent, component::Connector,
};

#[derive(Debug)]
pub struct ChannelList {
    channels: Connector<channel::Channel>,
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

            #[name = "channels"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,

                adw::PreferencesGroup {
                    adw::ExpanderRow {
                        set_title: "Default Channel",
                        set_subtitle: "5 users",

                        add_prefix = &adw::Avatar::new(40, Some("Default Channel"), true) {
                            // set_custom_image: Some(&img),
                        },

                        add_suffix = &gtk::MenuButton {
                            set_tooltip_text: Some("Channel Menu"),
                            set_icon_name: "view-more-symbolic",
                            add_css_class: "flat",
                            set_menu_model: Some(&channel_menu),
                            set_valign: gtk::Align::Center,
                        },

                        add_suffix = &gtk::Button::with_label("Join") {
                            set_valign: gtk::Align::Center,
                        },

                        add_suffix = &gtk::Image {
                            set_icon_name: Some("microphone-sensitivity-high-symbolic"),
                            set_visible: true,
                        },

                        add_row = &gtk::Box {
                            set_margin_all: 10,
                            set_spacing: 10,
                            set_orientation: gtk::Orientation::Vertical,

                            gtk::Label {
                                set_label: "This is the default channel",
                                set_wrap: true,
                                set_wrap_mode: gdk::pango::WrapMode::WordChar,
                                set_xalign: 0.0,
                            },

                            adw::PreferencesGroup {
                                adw::ActionRow {
                                    set_title: "Alice",
                                    add_prefix: &adw::Avatar::new(30, Some("Alice"), true),
                                    add_suffix = &gtk::MenuButton {
                                        set_tooltip_text: Some("User menu"),
                                        set_icon_name: "view-more-symbolic",
                                        add_css_class: "flat",
                                        set_menu_model: Some(&channel_menu),
                                        set_valign: gtk::Align::Center,
                                    },
                                },

                                adw::ActionRow {
                                    set_title: "Bob",
                                    #[name = "avatar"]
                                    add_prefix = &adw::Avatar::new(30, Some("Bob"), true) {
                                        add_css_class: "user-avatar",
                                        add_css_class: "speaking",
                                        set_valign: gtk::Align::Center,
                                    },
                                    add_suffix = &gtk::MenuButton {
                                        set_tooltip_text: Some("User menu"),
                                        set_icon_name: "view-more-symbolic",
                                        add_css_class: "flat",
                                        set_menu_model: Some(&channel_menu),
                                        set_valign: gtk::Align::Center,
                                    },
                                },
                            },
                        },
                    },
                },
                adw::PreferencesGroup {
                    set_margin_start: 20,

                    adw::ExpanderRow {
                        set_title: "Test Channel",
                        set_subtitle: "5 users",

                        add_prefix = &adw::Avatar::new(40, Some("Test Channel"), true) {
                            // set_custom_image: Some(&img),
                        },

                        add_suffix = &gtk::MenuButton {
                            set_tooltip_text: Some("Menu"),
                            set_icon_name: "open-menu-symbolic",
                            set_menu_model: Some(&channel_menu),
                            set_valign: gtk::Align::Center,
                        },

                        add_suffix = &gtk::Button::with_label("Leave") {
                            set_valign: gtk::Align::Center,
                            add_css_class: "destructive-action",

                            adw::ButtonContent {
                                set_icon_name: "application-exit-symbolic",
                                set_label: "Leave",
                            },
                        },

                        add_suffix = &gtk::Image {
                            set_icon_name: Some("microphone-sensitivity-high-symbolic"),
                            set_visible: true,
                        },

                        add_row = &gtk::Box {
                            set_margin_all: 10,
                            set_orientation: gtk::Orientation::Vertical,

                            adw::PreferencesGroup {
                                adw::ActionRow {
                                    set_title: "Alice",
                                    add_prefix: &adw::Avatar::new(30, Some("Alice"), true),
                                    add_suffix = &gtk::MenuButton {
                                        set_tooltip_text: Some("User menu"),
                                        set_icon_name: "open-menu-symbolic",
                                        set_menu_model: Some(&channel_menu),
                                        set_valign: gtk::Align::Center,
                                    },
                                },

                                adw::ActionRow {
                                    set_title: "Bob",
                                    add_prefix: &adw::Avatar::new(30, Some("Bob"), true),
                                },
                            },
                        },
                    },
                },
            },
        }
    }

    fn init(
        (): Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let widgets = view_output!();

        let channels = channel::Channel::builder().launch(channel::Init {
            name: "Default Channel".to_string(),
            topic: Some("Channel topic".to_string()),
            description: Some("This is the default channel the default channel the default channel the default channel the default channel".to_string()),
            client_count: 3,
            nesting_level: 0,
        });

        widgets.channels.append(channels.widget());

        let model = ChannelList { channels };

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {}
}
