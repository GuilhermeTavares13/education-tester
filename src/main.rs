mod controllers;
mod database;
#[cfg(test)]
mod tests;

use slint::{ComponentHandle, LogicalSize};

slint::slint! {
    #[edition = "1.19"]
    export { AppWindow } from "../views/app-window.slint";
    export { ProfileListItem, ProfileWindow } from "../views/profile-window.slint";
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--quiz")
    {
        run_maximized(AppWindow::new()?, LogicalSize::new(742.0, 528.0))?;
    } else {
        let profiles = controllers::profile::create_profile_selector()?;
        run_maximized(profiles, LogicalSize::new(626.0, 494.0))?;
    }

    Ok(())
}

fn run_maximized(
    component: impl ComponentHandle,
    restore_size: LogicalSize,
) -> Result<(), slint::PlatformError> {
    let window = component.window();

    // Set the restore size explicitly so startup sizing does not undo maximization.
    window.set_size(restore_size);
    window.set_maximized(true);

    component.run()
}
