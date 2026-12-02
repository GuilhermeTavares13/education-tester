# Education Tester

Education Tester is an early Windows desktop app for students to practice with question banks and review their answers. It's also a hands-on project for learning Rust, with Slint for the interface and Rust for the planned question parsing and grading logic.

## Current state

The app opens a maximized profile selector that lists the profiles stored in `data/library.sqlite3`. The quiz prototype has a subject sidebar, a question counter, sample answer choices, and Back and Continue buttons. Navigation, question bank imports, answer submission, and grading are still planned.

## Run locally

On Windows, install Rust and Cargo with rustup. If you use the default MSVC toolchain, you'll also need the Visual Studio C++ build tools.

Run this command from the repository root.

```powershell
cargo run
```

Cargo builds the app and opens the profile selector. Use `cargo run -- --quiz` to preview the quiz directly. The first build downloads any missing dependencies. Use `cargo check` for a quick compilation check and `cargo fmt --check` to check Rust formatting.

## Planned practice flow

1. Load a question bank from a JSON file with multiple-choice and written questions.
2. Work through one question at a time and see feedback after submitting an answer.
3. Review a written response alongside the expected key points and reveal a sample answer when ready.

The question bank format and grading rules are still open. AI feedback is a possible later addition to written-answer self-review.

## Where to start in the code

- [`src/main.rs`](src/main.rs) starts the selected window.
- [`views/profile-window.slint`](views/profile-window.slint) defines the profile selector.
- [`views/app-window.slint`](views/app-window.slint) defines the quiz layout and its visual components.
- [`mockups/app.excalidraw`](mockups/app.excalidraw) contains the design mockup.
