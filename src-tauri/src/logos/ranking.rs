use super::{
    names::{match_names, Match},
    Logo,
};
use crate::config::check_image_url;
use std::{cmp::Reverse, collections::HashSet};

const LIMIT: usize = 6;

/// Keeps the logos whose name matches, best first, without duplicates.
pub fn rank_logos(wanted: &str, found: Vec<Logo>) -> Vec<Logo>
{
    let mut seen = HashSet::new();
    let mut ranked: Vec<_> = found
        .into_iter()
        .map(|logo| (match_names(wanted, &logo.name), logo))
        .filter(|(rank, _)| *rank != Match::None)
        .filter(|(_, logo)| check_image_url(&logo.url).is_ok())
        .filter(|(_, logo)| seen.insert(logo.url.clone()))
        .collect();

    ranked.sort_by_key(|(rank, _)| Reverse(*rank));
    ranked
        .into_iter()
        .take(LIMIT)
        .map(|(rank, logo)| Logo { sure: rank >= Match::WithTagline, ..logo })
        .collect()
}
