mod channel;
mod channel_list;

use gio::prelude::ApplicationExt as _;
use gtk::prelude::{GtkWindowExt as _, WidgetExt as _};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, SimpleComponent,
    component::Connector,
};

#[derive(Debug)]
pub enum Input {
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

            #[name = "main"]
            adw::ToolbarView {
                add_top_bar = &adw::HeaderBar {
                    pack_end = &gtk::MenuButton {
                        set_tooltip_text: Some("Menu"),
                        set_icon_name: "open-menu-symbolic",
                        set_primary: true,
                        set_menu_model: Some(&primary_menu)
                    },
                },
            }
        }
    }

    fn init(
        (): Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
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
        }
    }
}
