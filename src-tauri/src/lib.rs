//! KnowledgeRecaller: Markdown knowledge base flashcard app.
//!
//! `parser` turns `.md` files into cards, `db` stores them in SQLite, and the Tauri
//! shell in [`app`] exposes them to the WebView in `web/`.

pub mod app;
pub mod db;
pub mod parser;

pub fn run() {
    app::run();
}
