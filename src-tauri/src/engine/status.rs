use crate::discord::Link;
use serde::Serialize;
use std::collections::HashMap;

/// `Running` stands for an app that is open but not displayed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", content = "message", rename_all = "camelCase")]
pub enum Status {
    Stopped,
    Running,
    Connecting,
    Shown,
    Error(String),
}

pub type Statuses = HashMap<String, Status>;

impl From<Link> for Status {
    fn from(link: Link) -> Self
    {
        match link {
            Link::Connecting => Self::Connecting,
            Link::Shown => Self::Shown,
            Link::Failed(message) => Self::Error(message),
        }
    }
}
