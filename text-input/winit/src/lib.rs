//! Drives a [`TextInputClient`] from stock winit (`0.31.0-beta.5`), on every platform.
//!
//! winit's IME interface is push-model: the system sends [`Ime`](winit_core::event::Ime) events
//! and the application tells it about the caret through
//! [`Window::request_ime_update`](winit_core::window::Window::request_ime_update). This crate
//! adapts that to the pull-model [`TextInputClient`]:
//!
//! - [`TextInputHandler`] extends [`ApplicationHandler`](winit_core::application::ApplicationHandler)
//!   with [`text_input`](TextInputHandler::text_input), which hands out the focused document.
//! - [`TextInputApp`] wraps a `TextInputHandler` and is what is passed to `EventLoop::run_app`.
//!   It applies `Ime` events to the document and keeps the input method's view of it (surrounding
//!   text, cursor area, hint and purpose) up to date.
//! - [`WindowTextInputExt`] is how the application tells the system that it changed something
//!   itself, and shows or hides the input method.
//! - [`Plain`] wraps an ordinary `ApplicationHandler` that has no text input.
//!
//! The translation itself is available as plain functions ([`apply_ime_event`],
//! [`ime_request_data`], [`action_for_key`], [`apply_key_event`]) for applications that would
//! rather not use the wrapper.
//!
//! For push-model platforms (Wayland, X11) this is all that can be done. Pull-model platforms
//! (Android, macOS, iOS, Windows TSF) can do more by reading the `TextInputClient` directly from
//! the backend; the application-facing interface here is meant to stay the same when they do.

mod handler;
mod key;
mod translate;
mod window_ext;

pub use handler::{Plain, TextInputApp, TextInputHandler};
pub use key::{action_for_key, apply_key_event};
pub use text_input_client::{self, TextInputClient, TextInputUpdate};
pub use translate::{
    apply_ime_event, cursor_area, hint_and_purpose, ime_request_data, surrounding_text,
};
pub use window_ext::WindowTextInputExt;

#[cfg(test)]
mod tests;
