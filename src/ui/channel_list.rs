use adw::prelude::{ActionRowExt as _, ExpanderRowExt as _, PreferencesRowExt as _};
use gtk::prelude::{BoxExt as _, ListBoxRowExt, OrientableExt as _, WidgetExt as _};
use relm4::{ComponentParts, ComponentSender, SimpleComponent};

#[derive(Debug)]
pub struct ChannelList {}

#[relm4::component(pub)]
impl SimpleComponent for ChannelList {
    type Init = ();
    type Input = ();
    type Output = ();

    view! {
        adw::Clamp {
            set_maximum_size: 600,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,

                adw::PreferencesGroup {
                    adw::ExpanderRow {
                        set_title: "Default Channel",
                        set_subtitle: "5 users",

                        add_prefix = &adw::Avatar::new(30, Some("Default Channel"), true) {
                            // set_custom_image: Some(&img),
                        },

                        add_suffix = &gtk::Button::with_label("Join") {
                            set_valign: gtk::Align::Center,
                        },

                        add_row = &adw::ActionRow {
                            set_title: "guhinim",
                            add_prefix: &adw::Avatar::new(30, Some("guhinim"), true),
                        },

                        add_row = &adw::ActionRow {
                            set_title: "steenuil",
                            add_prefix: &adw::Avatar::new(30, Some("steenuil"), true),
                        },
                    },
                },
                adw::PreferencesGroup {
                    set_margin_start: 20,

                    adw::ExpanderRow {
                        set_title: "ayy lmao",
                        set_subtitle: "5 users",
                        add_suffix = &gtk::Button::with_label("Leave") {
                            set_valign: gtk::Align::Center,
                        },

                        add_suffix = &gtk::Image {
                            set_icon_name: Some("microphone-sensitivity-high-symbolic"),
                        },

                        add_row = &adw::ActionRow {
                            set_title: "guhinim",
                            add_prefix: &adw::Avatar::new(30, Some("guhinim"), true),
                        },

                        add_row = &adw::ActionRow {
                            set_title: "steenuil",
                            add_prefix: &adw::Avatar::new(30, Some("steenuil"), true),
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
        let model = ChannelList {};

        ComponentParts { model, widgets }
    }
}

impl Default for ChannelList {
    fn default() -> Self {
        Self {}
    }
}
