use crate::{
    config::{ActivityKind, Entry},
    discord::{
        build_activity,
        frame::{read_frame, OP_FRAME},
    },
};
use serde_json::json;

const STARTED: u64 = 10;

#[test]
fn leaves_out_empty_fields()
{
    let entry = Entry { name: "Editor".into(), ..Default::default() };
    let activity = build_activity(&entry, ActivityKind::Playing, STARTED);
    let expected =
        json!({ "name": "Editor", "type": 0, "status_display_type": 0 });

    assert_eq!(activity, expected);
}

#[test]
fn has_every_field()
{
    let entry: Entry = serde_json::from_value(json!({
        "name": "Editor",
        "details": "Cutting",
        "state": "Scene 2",
        "imageUrl": "https://a.io/i.png",
        "showElapsed": true,
        "buttons": [{ "label": "Site", "url": "https://a.io" }],
    }))
    .unwrap();
    let activity = build_activity(&entry, ActivityKind::Watching, STARTED);

    assert_eq!(activity["type"], 3);
    assert_eq!(activity["details"], "Cutting");
    assert_eq!(activity["state"], "Scene 2");
    assert_eq!(activity["timestamps"]["start"], 10_000);
    assert_eq!(activity["assets"]["large_image"], "https://a.io/i.png");
    assert_eq!(activity["buttons"], json!(entry.buttons));
}

#[test]
fn numbers_every_kind_as_discord_does()
{
    let kinds = [
        (ActivityKind::Playing, 0),
        (ActivityKind::Listening, 2),
        (ActivityKind::Watching, 3),
        (ActivityKind::Competing, 5),
    ];

    for (kind, number) in kinds {
        let activity = build_activity(&Entry::default(), kind, STARTED);
        assert_eq!(activity["type"], number);
    }
}

#[test]
fn refuses_oversized_frames()
{
    let mut head = OP_FRAME.to_le_bytes().to_vec();

    head.extend(u32::MAX.to_le_bytes());
    assert!(read_frame(&mut head.as_slice()).is_err());
}
