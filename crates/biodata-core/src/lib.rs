//! Core of the Vivah Biodata Maker: model, validation and HTML rendering.
//! Contains no UI and no platform code, so it is shared by the web, desktop
//! and Android builds.

pub mod assets;
pub mod date;
pub mod design;
pub mod format;
pub mod labels;
pub mod labels_more;
pub mod model;
pub mod ornaments;
pub mod render;
pub mod sample;
pub mod suggestions;
pub mod translit;
pub mod update;
pub mod validate;

pub use date::Date;
pub use model::*;
pub use ornaments::Decor;
pub use render::{escape_html, render_html, render_text, safe_photo};
pub use sample::sample;
pub use validate::{completeness, validate, Issue, Severity};
