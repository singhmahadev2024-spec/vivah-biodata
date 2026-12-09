//! Core of the Vivah Biodata Maker: model, validation and HTML rendering.
//! Contains no UI and no platform code, so it is shared by the web, desktop
//! and Android builds.

pub mod date;
pub mod labels;
pub mod model;
pub mod render;
pub mod sample;
pub mod suggestions;
pub mod validate;

pub use date::Date;
pub use model::*;
pub use render::{escape_html, render_html, safe_photo};
pub use sample::sample;
pub use validate::{validate, Issue, Severity};
