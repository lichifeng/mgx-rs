#![doc = include_str!("../README.md")]

mod error;
pub use error::{Error, Result};

mod cursor;
mod draw_map;
pub use draw_map::{draw_map, draw_map_png};
mod from_file;
pub use from_file::{from_file, open_file};
mod mapcolors;
mod parser;
pub use parser::Parser;
mod record;
pub use record::*;
mod body_parser;
mod guess_winner;
mod guid;
mod output;
pub use output::Lang;
mod translations;
