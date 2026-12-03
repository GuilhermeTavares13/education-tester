mod controllers;
mod database;
#[cfg(test)]
mod tests;

use slint::{ComponentHandle, LogicalSize, Window};

slint::slint! {
    #[edition = "1.19"]
    export { AppWindow } from "../views/app-window.slint";
    export { ProfileListItem, ProfileWindow } from "../views/profile-window.slint";
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let quiz = AppWindow::new()?;
    set_maximized(quiz.window(), LogicalSize::new(742.0, 528.0));

    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--quiz")
    {
        quiz.run()?;
    } else {
        let profiles = controllers::profile::create_profile_selector(quiz)?;
        set_maximized(profiles.window(), LogicalSize::new(626.0, 494.0));
        profiles.run()?;
    }

    Ok(())
}

fn set_maximized(window: &Window, restore_size: LogicalSize) {
    // Set the restore size explicitly so startup sizing does not undo maximization.
    window.set_size(restore_size);
    window.set_maximized(true);
}
