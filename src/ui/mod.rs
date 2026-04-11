mod channel;
mod channel_list;
mod user;

use std::collections::HashMap;

use gio::prelude::ApplicationExt as _;
use gtk::prelude::{GtkWindowExt as _, WidgetExt as _};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, SimpleComponent,
    component::Connector,
};

#[derive(Debug)]
pub enum Input {
    Connected,
    ChannelList(HashMap<tsclientlib::ChannelId, tsclientlib::data::Channel>),
    AddUser(tsclientlib::data::Client),
    RemoveUser(tsclientlib::ChannelId, tsclientlib::ClientId),
    Placeholder,
    Quit,
}

#[derive(Debug)]
pub struct Model {
    channel_list: Connector<channel_list::ChannelList>,
}

#[relm4::component(pub)]
impl SimpleComponent for Model {
    type Init = ();
    type Input = Input;
    type Output = ();

    menu! {
        primary_menu: {
        }
    }

    view! {
        adw::ApplicationWindow {
            set_title: Some("Tsundora"),

            adw::ToolbarView {
                add_top_bar = &adw::HeaderBar {
                    pack_end = &gtk::MenuButton {
                        set_tooltip_text: Some("Menu"),
                        set_icon_name: "open-menu-symbolic",
                        set_primary: true,
                        set_menu_model: Some(&primary_menu)
                    },
                },

                #[name = "main"]
                #[wrap(Some)]
                set_content = &adw::OverlaySplitView {
                    set_sidebar_position: gtk::PackType::End,

                    #[wrap(Some)]
                    set_sidebar = &gtk::CenterBox {

                        #[wrap(Some)]
                        set_center_widget = &gtk::Label {
                            set_label: "Chat, perhaps",
                        }
                    }
                }
            },
        }
    }

    fn init(
        (): Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        relm4::set_global_css(
            r#"
            .user-avatar {
                border-radius: 999px;
                outline: 2px solid transparent;
                outline-offset: 2px;
                transition: outline-color 200ms ease-in-out;
            }

            .speaking {
                outline-color: @accent_bg_color;
            }
            "#,
        );

        let widgets = view_output!();

        let clist = channel_list::ChannelList::builder().launch(());

        widgets.main.set_content(Some(clist.widget()));

        let model = Model {
            channel_list: clist,
        };

        ComponentParts { widgets, model }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>) {
        match msg {
            Input::Quit => relm4::main_adw_application().quit(),

            Input::ChannelList(channels) => {
                for channel in channels.into_values() {
                    self.channel_list
                        .sender()
                        .emit(channel_list::Input::AddChannel(channel));
                }
            }

            Input::AddUser(user) => {
                self.channel_list
                    .sender()
                    .emit(channel_list::Input::AddUser(user));
            }

            Input::RemoveUser(channel_id, user_id) => {
                self.channel_list
                    .sender()
                    .emit(channel_list::Input::RemoveUser(channel_id, user_id));
            }

            _ => {}
        }
    }
}
