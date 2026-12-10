//! A provider stream dropped mid-block (bl-4e91): the in-band `error`
//! outranks anything the staging sink says about the content it cut
//! short. Built from the shape a dropped stream really has: brazen
//! `content_stop`s the cut block, then emits the in-band transport
//! error, then `end`.

use super::*;

const MESSAGE_START: &str = r#"{"type":"message_start","v":1,"role":"assistant"}"#;
const DROPPED: &str = r#"{"type":"error","kind":"transport","message":"transport stream dropped","provider_detail":null}"#;
const END: &str = r#"{"type":"end"}"#;

fn stream(lines: &[&str]) -> Vec<u8> {
    lines
        .iter()
        .flat_map(|l| [l.as_bytes(), b"\n".as_slice()].concat())
        .collect()
}

/// A thinking block, then a tool call whose input the drop cut inside a
/// string — so the sink's parse at `content_stop` fails.
fn dropped_mid_tool_input() -> Vec<u8> {
    stream(&[
        MESSAGE_START,
        r#"{"type":"content_start","index":0,"kind":{"thinking":{"id":"rs_1"}}}"#,
        r#"{"type":"content_delta","index":0,"delta":{"thinking_delta":"plan"}}"#,
        r#"{"type":"content_stop","index":0}"#,
        r#"{"type":"content_start","index":1,"kind":{"tool_use":{"id":"call_1","name":"write_summary"}}}"#,
        r#"{"type":"content_delta","index":1,"delta":{"json_delta":"{\"summary\":\"wired"}}"#,
        r#"{"type":"content_delta","index":1,"delta":{"json_delta":" networking,"}}"#,
        r#"{"type":"content_stop","index":1}"#,
        DROPPED,
        END,
    ])
}

/// A text block the drop cut and brazen stopped, then a thinking block
/// it cut and never stopped — the sink accepts both as content.
fn dropped_mid_text_and_thinking() -> Vec<u8> {
    stream(&[
        MESSAGE_START,
        r#"{"type":"content_start","index":0,"kind":{"text":{}}}"#,
        r#"{"type":"content_delta","index":0,"delta":{"text_delta":"half a sente"}}"#,
        r#"{"type":"content_stop","index":0}"#,
        r#"{"type":"content_start","index":1,"kind":{"thinking":{}}}"#,
        r#"{"type":"content_delta","index":1,"delta":{"thinking_delta":"half a thou"}}"#,
        DROPPED,
        END,
    ])
}

/// The same error arriving with no partial content at all.
fn dropped_before_content() -> Vec<u8> {
    stream(&[MESSAGE_START, DROPPED, END])
}

/// Drive `attempts` copies of `reply` under a three-attempt cap; returns
/// the outcome, the sleeps, the attempt count and the staging bytes.
fn drive_dropped(attempts: Vec<Vec<u8>>) -> (Result<(), Error>, usize, usize, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("steps/c/001/response.json");
    let (r, sleeps, stdins) = run_at(
        &path,
        attempts.into_iter().map(Ok).collect(),
        retry(3),
        false,
    );
    let staging = std::fs::read_to_string(staging_path_for(&path)).unwrap();
    (r, sleeps, stdins.len(), staging)
}

/// Every attempt drops: the call fails as the transport error, after the
/// full three attempts, exactly as the content-free drop does.
fn assert_reported_as_the_bare_drop(shape: fn() -> Vec<u8>, cut: &str) {
    let (bare, bare_sleeps, bare_attempts, _) = drive_dropped(vec![dropped_before_content(); 3]);
    let (r, sleeps, attempts, staging) = drive_dropped(vec![shape(); 3]);
    let (err, bare_err) = (r.unwrap_err(), bare.unwrap_err());
    assert!(matches!(err, Error::AdapterError { .. }), "{err}");
    assert_eq!(err.to_string(), bare_err.to_string());
    assert!(
        err.to_string().contains("transport stream dropped"),
        "{err}"
    );
    assert_eq!((attempts, sleeps), (bare_attempts, bare_sleeps));
    assert_eq!((attempts, sleeps), (3, 2), "retried to the cap");
    assert!(
        !staging.contains(cut),
        "cut content left in staging: {staging}"
    );
}

#[test]
fn a_drop_mid_tool_input_is_the_transport_error_not_the_sinks_parse() {
    assert_reported_as_the_bare_drop(dropped_mid_tool_input, "write_summary");
}

#[test]
fn a_drop_mid_text_or_thinking_is_the_transport_error_too() {
    assert_reported_as_the_bare_drop(dropped_mid_text_and_thinking, "half a");
}

#[test]
fn a_drop_mid_tool_input_retries_and_commits_only_the_clean_attempt() {
    let clean = text_stream("recovered", FinishReason::Stop);
    let (r, sleeps, attempts, staging) = drive_dropped(vec![dropped_mid_tool_input(), clean]);
    r.unwrap();
    assert_eq!((attempts, sleeps), (2, 1));
    assert!(staging.contains("recovered"), "{staging}");
    assert!(
        !staging.contains("write_summary"),
        "the cut call was committed: {staging}"
    );
}

#[test]
fn a_bad_tool_input_with_no_error_is_still_the_sinks_parse() {
    let mut bytes = stream(&[
        MESSAGE_START,
        r#"{"type":"content_start","index":0,"kind":{"tool_use":{"id":"t1","name":"bash"}}}"#,
        r#"{"type":"content_delta","index":0,"delta":{"json_delta":"{ not json"}}"#,
        r#"{"type":"content_stop","index":0}"#,
    ]);
    bytes.extend(line(&Event::Finish {
        reason: FinishReason::ToolUse,
    }));
    bytes.extend(stream(&[END]));
    let (r, sleeps, attempts, _) = drive_dropped(vec![bytes]);
    assert!(matches!(r, Err(Error::AdapterJson(_))));
    assert_eq!(
        (attempts, sleeps),
        (1, 0),
        "a protocol fault is not retried"
    );
}
