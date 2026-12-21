//! Data-Visualizer desktop app.

mod app;
mod charts;
mod charts_tab;
mod data_tab;
mod files_tab;
mod format;
mod settings_view;
mod summary_view;
mod tabs;
mod theme;

fn main() -> iced::Result {
    iced::application(app::App::new, app::App::update, app::App::view)
        .title("Data-Visualizer")
        .theme(app::App::theme)
        .subscription(app::App::subscription)
        .run()
}
