use adw::prelude::{ActionRowExt as _, PreferencesRowExt as _};
use gtk::prelude::WidgetExt as _;
use relm4::{RelmWidgetExt as _, prelude::FactoryComponent};

#[derive(Debug)]
pub struct Init {
    pub name: String,
    pub is_speaking: bool,
}

#[derive(Debug)]
pub struct User {
    name: String,
    is_speaking: bool,
}

relm4::new_action_group!(pub UserActionGroup, "user");
relm4::new_stateless_action!(PlaceholderAction, UserActionGroup, "placeholder");

#[relm4::factory(pub)]
impl FactoryComponent for User {
    type Init = Init;
    type Input = ();
    type Output = ();
    type CommandOutput = ();
    type ParentWidget = adw::PreferencesGroup;

    menu! {
        user_menu: {
            section! {
                "User Info" => PlaceholderAction,
            },
        }
    }

    view! {
        #[root]
        adw::ActionRow {
            #[watch]
            set_title: &self.name,

            add_prefix = &adw::Avatar::new(30, Some(&self.name), true) {
                #[watch]
                set_text: Some(&self.name),

                #[watch]
                set_class_active[self.is_speaking]: "speaking",

                add_css_class: "user-avatar",
                set_valign: gtk::Align::Center,
            },

            add_suffix = &gtk::MenuButton {
                set_tooltip_text: Some("User Menu"),
                set_icon_name: "view-more-symbolic",
                add_css_class: "flat",
                set_menu_model: Some(&user_menu),
                set_valign: gtk::Align::Center,
            },
        }
    }

    fn init_model(
        init: Self::Init,
        _index: &Self::Index,
        _sender: relm4::FactorySender<Self>,
    ) -> Self {
        User {
            name: init.name,
            is_speaking: init.is_speaking,
        }
    }

    fn update(&mut self, (): Self::Input, _sender: relm4::FactorySender<Self>) {}
}
