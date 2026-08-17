use adw::prelude::*;
use gtk::gio;

use crate::{i18n::gettext, icons};

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(&gettext("Gnome Rusty Starter"))
        .default_width(820)
        .default_height(560)
        .build();
    window.set_size_request(420, 320);

    let header = adw::HeaderBar::new();

    let menu_button = gtk::MenuButton::builder()
        .icon_name(icons::MAIN_MENU)
        .tooltip_text(gettext("Main Menu"))
        .primary(true)
        .build();
    menu_button.set_menu_model(Some(&primary_menu_model()));
    header.pack_end(&menu_button);

    let header_bar = adw::ToolbarView::builder().build();
    header_bar.add_top_bar(&header);

    let placeholder = gtk::Label::builder()
        .label(&gettext("Starter window. Replace this with your application content."))
        .vexpand(true)
        .hexpand(true)
        .build();
    placeholder.add_css_class("dim-label");
    header_bar.set_content(Some(&placeholder));

    window.set_content(Some(&header_bar));

    window
}

fn primary_menu_model() -> gio::MenuModel {
    let menu = gio::Menu::new();
    menu.append(Some(&gettext("About")), Some("app.about"));
    menu.append(Some(&gettext("Quit")), Some("app.quit"));

    menu.into()
}
