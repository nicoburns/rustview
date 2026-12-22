#![deny(unsafe_op_in_unsafe_fn)]

pub use jni;
pub use ndk;

mod accessibility;
pub use accessibility::*;
#[allow(warnings)]
mod bindings;
pub use bindings::android::{
    graphics::Rect,
    os::{Bundle, IBinder},
};
mod callback_ctx;
pub use callback_ctx::*;
mod context;
pub use context::*;
mod events;
pub use events::*;
mod handle;
pub use handle::*;
mod ime;
pub use ime::*;
mod insets;
pub use insets::*;
mod native;
#[allow(warnings)]
mod rust_view_bindings;
mod surface;
pub use surface::*;
mod util;
mod view;
pub use view::*;
mod view_configuration;
pub use view_configuration::*;
