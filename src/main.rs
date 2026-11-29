use slint::{ComponentHandle, LogicalSize};

slint::slint! {
    #[edition = "1.19"]
    export { AppWindow } from "../ui/app-window.slint";
}

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let window = app.window();

    // Set the restore size explicitly so startup sizing does not undo maximization.
    window.set_size(LogicalSize::new(742.0, 528.0));
    window.set_maximized(true);

    app.run()
}
