# AGENTS.md

## Project

`education-tester` is a Windows desktop app for students to practice with a question bank. Building it is also a way for the maintainer to learn Rust. The project uses Rust edition 2024 and Slint.

`Cargo.toml` declares Slint, and `src/main.rs` defines and runs an inline `slint!` welcome window. The question bank, quiz flow, and grading are still at the design stage.

## Design discussed so far

- **Question banks.** A proposed starting point is one JSON file per bank with multiple-choice and written questions. A Rust `Question` enum can represent the two variants, and `Result` can surface import errors. Multiple-choice options can use stable IDs so shuffling preserves the correct answer.
- **Practice flow.** The proposed Slint interface shows one question per screen, with large choice buttons or a text field. After submission, students see feedback. For written answers, keep their response visible beside the expected key points and let them reveal a sample answer for self-review.
- **Written-answer feedback.** If AI feedback is added, the suggested first integration is one direct model API call per submitted written answer. Send the question, expected key points, a sample answer, and the student's response. Return feedback against the key points and keep self-review available if the request fails. Keep API keys out of source and use example responses for local tests.

The JSON schema, storage format, grading rubric, and model provider are open decisions. Treat the earlier examples and mockups as design references.

## Working on the app

- Make small changes that the maintainer can run and understand. Explain new Rust concepts in plain language using an example from the change.
- Use Slint for rendering and user interaction. As quiz logic grows, keep parsing and deterministic grading in Rust so they can be checked independently of the UI.
- Work from the repository root. Use `cargo run` to open the app and `cargo check` to check compilation. Run `cargo fmt --check` after Rust edits and `cargo test` when changing tested behavior or adding tests.
