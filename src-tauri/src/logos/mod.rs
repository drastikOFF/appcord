mod finder;
mod image;
mod names;
mod ranking;
mod sources;
#[cfg(test)]
mod tests;

pub use finder::Finder;

use serde::Serialize;

/// `sure` means that the logo can be used without asking.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Logo {
    pub name: String,
    pub url: String,
    pub source: &'static str,
    pub sure: bool,
}
