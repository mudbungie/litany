//! A block's opaque replay token (bl-f81b): a `signature_delta` folds
//! onto the in-progress thinking or tool-use block, the sealed entry
//! stores it, and the request composed from that entry carries it in the
//! key brazen's v=1 request decoder reads. The signature bytes here are
//! invented; nothing about their shape matters to the sink.

use super::*;
use crate::prompt::dispatch::{assembler, canonical};
use brazen::CanonicalRequest;

const SIG: &str = "fake-sig-notreal";

fn thinking(signature: Option<&str>) -> Content {
    Content::Thinking {
        text: "mull".into(),
        signature: signature.map(Into::into),
        id: None,
        encrypted_content: None,
    }
}

/// One thinking block — `mull`, then `extra` deltas — sealed.
fn seal_thinking(dir: &TempDir, extra: &[Delta]) -> (Vec<Content>, std::path::PathBuf) {
    let (mut w, path) = new_writer(dir);
    w.begin_segment();
    let mut events = vec![
        start(0, ContentKind::Thinking { id: None }),
        delta(0, Delta::ThinkingDelta("mu".into())),
        delta(0, Delta::ThinkingDelta("ll".into())),
    ];
    events.extend(extra.iter().cloned().map(|d| delta(0, d)));
    events.push(stop(0));
    feed_all(&mut w, &events);
    w.seal().unwrap();
    (entry::blocks(&std::fs::read(&path).unwrap()), path)
}

#[test]
fn a_signature_delta_is_stored_on_the_thinking_block() {
    // Split across two deltas to pin the fold as a concatenation, the
    // way brazen's own sinks fold it.
    let dir = TempDir::new().unwrap();
    let (half, rest) = SIG.split_at(4);
    let (blocks, _) = seal_thinking(
        &dir,
        &[
            Delta::SignatureDelta(half.into()),
            Delta::SignatureDelta(rest.into()),
        ],
    );
    assert_eq!(blocks, vec![thinking(Some(SIG))]);
}

#[test]
fn a_thinking_block_with_no_signature_delta_stores_null() {
    let dir = TempDir::new().unwrap();
    let (_, path) = seal_thinking(&dir, &[]);
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        v["content"][0],
        json!({"type": "thinking", "text": "mull", "signature": null})
    );
}

#[test]
fn a_signature_delta_on_a_tool_block_is_stored_as_its_signature() {
    // Google's `thoughtSignature` rides the same delta onto the call.
    let dir = TempDir::new().unwrap();
    let (mut w, path) = new_writer(&dir);
    w.begin_segment();
    feed_all(
        &mut w,
        &[
            start(
                0,
                ContentKind::ToolUse {
                    id: "t1".into(),
                    name: "bash".into(),
                },
            ),
            delta(0, Delta::JsonDelta("{}".into())),
            delta(0, Delta::SignatureDelta(SIG.into())),
            stop(0),
        ],
    );
    assert_eq!(
        sealed_blocks(w, &path),
        vec![Content::ToolUse {
            id: "t1".into(),
            name: "bash".into(),
            input: json!({}),
            signature: Some(SIG.into()),
        }]
    );
}

#[test]
fn the_request_composed_from_a_signed_entry_carries_the_signature() {
    // Seal, land the entry in a worktree's transcript, compose the
    // request exactly as a step does, and read it the way `bz` does:
    // brazen's v=1 request decoder, keyed `signature` on the block.
    let dir = TempDir::new().unwrap();
    let (_, staged) = seal_thinking(&dir, &[Delta::SignatureDelta(SIG.into())]);
    let messages = dir.path().join("wt/messages");
    std::fs::create_dir_all(&messages).unwrap();
    std::fs::write(messages.join("001-user.md"), "go").unwrap();
    std::fs::rename(staged, messages.join("002-claude-fable-5.json")).unwrap();

    let assembled = assembler::assemble(&dir.path().join("wt"), None).unwrap();
    let request = canonical::build_request(
        "m",
        "a1",
        "sys",
        assembled.messages,
        vec![],
        None,
        None,
        None,
    );
    let wire = serde_json::to_value(&request).unwrap();
    assert_eq!(
        wire["messages"][1]["content"][0],
        json!({"type": "thinking", "text": "mull", "signature": SIG})
    );
    let decoded: CanonicalRequest = serde_json::from_value(wire).unwrap();
    assert_eq!(decoded.messages[1].content, vec![thinking(Some(SIG))]);
}
