use crate::config::{ActivityKind, Entry};
use serde_json::{json, Value};

const MILLISECONDS: u64 = 1000;
const SHOW_NAME: u8 = 0;

/// `started` is a Unix time in seconds.
pub fn build_activity(entry: &Entry, kind: ActivityKind, started: u64)
    -> Value
{
    let mut activity = json!({
        "name": entry.name,
        "type": kind as u8,
        "status_display_type": SHOW_NAME,
    });

    for (key, text) in [("details", &entry.details), ("state", &entry.state)] {
        if !text.is_empty() {
            activity[key] = json!(text);
        }
    }
    add_extras(&mut activity, entry);
    if entry.show_elapsed && started > 0 {
        activity["timestamps"] = json!({ "start": started * MILLISECONDS });
    }
    activity
}

fn add_extras(activity: &mut Value, entry: &Entry)
{
    if !entry.image_url.is_empty() {
        activity["assets"] = json!({
            "large_image": entry.image_url,
            "large_text": entry.name,
        });
    }
    if !entry.buttons.is_empty() {
        activity["buttons"] = json!(entry.buttons);
    }
}
