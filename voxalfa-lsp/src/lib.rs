pub mod server;
pub mod services;
pub mod state;

mod transport;

#[cfg(not(target_arch = "wasm32"))]
pub mod native;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

mod actions;
mod builtin;
mod completion;
mod definition;
mod diagnostics;
mod directives;
mod docs;
mod parameters;
mod rename;
mod symbols;
mod utils;

pub use state::{Document, DocumentStore};

pub const SERVER_NAME: &str = "voxalfa-ls";
