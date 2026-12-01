use slint::{ComponentHandle, LogicalSize};

slint::slint! {
    #[edition = "1.19"]
    export { AppWindow } from "../ui/app-window.slint";
    export { ProfileWindow } from "../ui/profile-window.slint";
}

fn main() -> Result<(), slint::PlatformError> {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--quiz")
    {
        return run_maximized(AppWindow::new()?, LogicalSize::new(742.0, 528.0));
    }

    run_maximized(ProfileWindow::new()?, LogicalSize::new(626.0, 494.0))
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
