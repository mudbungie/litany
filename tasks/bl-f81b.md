+++
title = "Thinking signatures are dropped: the staging sink ignores signature_delta, so every stored thinking block has signature null and brazen omits it on replay"
created = 1796879051
updated = 1796880601
claimant = "Bagpipes-litany2"
priority = 2
root_commit = "12899370c9ec7a5ed7f8e26d3d4fb914ea6c3310"
+++
Found under brazen bl-b48e (2026-12-09). Every committed Anthropic thinking block is stored `{"type":"thinking","text":"","signature":null}` although brazen's v=1 stream for the same step carries the signature.

Evidence (one step of a dev-workspace conversation, model claude-fable-5-2, `reasoning: high`): `response.json` holds `content_start {kind:{thinking:{}}}`, ten `{"delta":{"thinking_delta":""}}`, then one `{"delta":{"signature_delta":"CAQS…"}}` (~3.6 KB), then `content_stop`. The step's `request.json` replays 11 assistant thinking blocks, all `signature: null`.

Where it is lost: `src/prompt/dispatch/staging.rs`. `StagingWriter::on_delta` matches only `(Thinking, ThinkingDelta)` and drops `Delta::SignatureDelta`; `finalize` hard-codes `signature: None` for thinking and for tool_use. The doc comment on `Block::Thinking` is stale: "The v=1 stream carries no signature (brazen drops the non-canonical `signature_delta`)". brazen has emitted `Delta::SignatureDelta` since bl-61a9 (brazen specs/anthropic-messages.md CR-A5: "a sink folds it onto `Content::Thinking.signature`"); the same delta carries Google's `thoughtSignature`, which folds onto `Content::ToolUse.signature`.

Fix: keep the signature on the in-progress block (Thinking and ToolUse), fold `SignatureDelta` into it, write it at `finalize`.

Why it matters: brazen's Anthropic encoder drops any `Thinking{signature: None}` on replay (it would 400). So today no prior thinking ever reaches the model, not even inside a tool-use turn, where Anthropic's docs say passing it back is required ("Required: within a tool-use turn, pass thinking blocks back", https://platform.claude.com/docs/en/build-with-claude/thinking, "Preserving thinking blocks"). The call does not fail; the model silently loses its reasoning between tool calls. Same loss for Gemini tool calls that need `thoughtSignature`.

Companion: brazen bl-b48e now sends `thinking.display: "summarized"`, so the text half of the block will fill in too once a new `bz` is installed.