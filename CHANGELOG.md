# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

One bullet per shipped change, imperative mood, with the `[bl-xxxx]` task id as
the trail back to the task that delivered it. Verification-gate closes (the
`tests` / `docs` / `alignment` subtasks every task carries) are process rather
than product and are not listed — they live in git and in the balls store.

This file is hand-maintained and is the only changelog authority: release-plz
never writes it (`changelog_update = false` in `release-plz.toml` — the
rationale lives in that file's header, bl-7558). Every delivery adds its own
bullet under `## [Unreleased]`; at release time `make promote-changelog
VERSION=x.y.z` stamps that section as the new version, before the release PR
merges — and the release PR now WAITS for it, since `release-plz.yml`'s
merge-release-pr job holds the merge until this file names the version that PR
proposes.

One bullet is written by no hand: a brazen pin move is `make ingest`'s, run
hourly by `.github/workflows/ingest.yml`, which adds the bullet and runs the
promotion itself (bl-5866).

That "every delivery" is **enforced, not merely asked for**:
`tests/changelog_completeness.rs` asserts that every `[bl-xxxx]` id on `main`
since the last `v*` tag appears in this file. Three exemptions and no more:
gate closes, id-less subjects (merges, the release bump), and the
`make promote-changelog` landing — which is recognized by its diff, never by
its wording (bl-47b4). It runs under `make check`, so a missing bullet fails
the next close rather than reaching a release.

## [Unreleased]

## [0.0.24](https://github.com/mudbungie/litany/compare/litany-v0.0.23...litany-v0.0.24) - 2027-01-01

- Pin brazen `=0.0.27`, ingested unattended from crates.io (`make ingest`). What the release carries is brazen's own changelog.

- **Thinking keeps its signature, so the model keeps its reasoning between tool calls.** Every stored thinking block had `signature: null`: the staging sink ignored the stream's `signature_delta`, and brazen omits an unsigned thinking block when it replays history to Anthropic, so no earlier reasoning ever reached the model. The signature is now stored on the block (and Google's `thoughtSignature` on its tool call) and rides every later request. Entries already stored stay unsigned and replay as before [bl-f81b]
- **A provider stream dropped mid-block is the transport error it is, and is retried.** When the drop cut a tool call's input short, the step failed once as `adapter emitted malformed v=1 event JSON` — the harness's own parse of the cut input, checked before the segment's in-band error. The in-band error now outranks the staging sink: the attempt is classified, retried and reported exactly as the same error with no partial content, and the cut blocks are discarded with it (nothing committed, no tool run) [bl-4e91]
- **compaction measures context, not turns: a `prompt_tokens` trigger, shipped as the default at `n: 150000`.** The commit clock compacted a conversation holding under 13,000 prompt tokens four minutes in — twenty commits of anything, a run of one-word turns included. `compaction.intermediate.trigger: prompt_tokens` is due when the last model call's whole prompt, as the provider reported it, reaches `n`; it needs no context window, so no provider row is declined under it. `n` is the operator's "nearly full": set it below the smallest window any role runs on. `window_percent` remains for rows that state a window; `keep_recent_tokens` at or over `n` is refused under the new trigger. Workspaces seeded from an older template keep their own `compaction:` block until it is edited [bl-b1ff]
- Make `make image` and `make mac-artifact` build again and say what they compile: both Containerfiles copy `workflows/` (the embedded default workflow, without which the build stage failed), and their comments name `aws-lc-sys` — not `ring` — as the adapter's C, with the 2026-12-03 ruling that lifted the aws-lc ban for post-quantum key exchange (X25519MLKEM768) [bl-a255]

## [0.0.23](https://github.com/mudbungie/litany/compare/litany-v0.0.22...litany-v0.0.23) - 2026-12-03

- Pin brazen `=0.0.26`, ingested unattended from crates.io (`make ingest`). What the release carries is brazen's own changelog.

## [0.0.22](https://github.com/mudbungie/litany/compare/litany-v0.0.21...litany-v0.0.22) - 2026-11-21

- Pin brazen `=0.0.25`, ingested unattended from crates.io (`make ingest`). What the release carries is brazen's own changelog.

## [0.0.21](https://github.com/mudbungie/litany/compare/litany-v0.0.20...litany-v0.0.21) - 2026-11-20

- Pin brazen `=0.0.24`, ingested unattended from crates.io (`make ingest`). What the release carries is brazen's own changelog.

## [0.0.20](https://github.com/mudbungie/litany/compare/litany-v0.0.19...litany-v0.0.20) - 2026-11-18

- Make Ingest's two self-healing endings green, so neither opens the alarm
  issue: a fast-forward refused because `main` moved while the gate ran (proved
  by fetching `main`, so any other push failure stays red), and a release still
  in flight — no tag yet for main's version — which `make ingest` now judges
  before writing anything. Both print their line, land nothing, and the next
  hourly run retries. A refused push with `main` unmoved says it is a hand's.
  [bl-b9fb] [bl-b26d]

## [0.0.19](https://github.com/mudbungie/litany/compare/litany-v0.0.18...litany-v0.0.19) - 2026-11-18

- Pin brazen `=0.0.23`, ingested unattended from crates.io (`make ingest`). What the release carries is brazen's own changelog.

## [0.0.18](https://github.com/mudbungie/litany/compare/litany-v0.0.17...litany-v0.0.18) - 2026-11-18

- Pin brazen `=0.0.22`, ingested unattended from crates.io (`make ingest`). What the release carries is brazen's own changelog.

## [0.0.17](https://github.com/mudbungie/litany/compare/litany-v0.0.16...litany-v0.0.17) - 2026-11-17

- Make a red unattended run reach somebody, once. Every scheduled workflow
  (`ingest.yml`, `store-scan.yml`) ends with `scripts/alarm.sh`: the first red
  run of a streak opens an issue titled `unattended run red: <workflow>` that
  mentions the repository owner, later red runs add nothing while it is open,
  and the next green run closes it. The open issue is the alarm's whole state.
  [bl-2146]

- Ingest a brazen release unattended. `make ingest` moves the pin's one home,
  the README's spellings of it and `Cargo.lock` to the newest non-yanked brazen
  on crates.io, and writes the changelog bullet already promoted to the version
  the release PR will propose; nothing newer is the same run leaving an empty
  diff. `.github/workflows/ingest.yml` runs it hourly, proves a moved tree
  through `ci.yml` on a branch, fast-forwards `main` and dispatches
  `release-plz.yml`, whose release-PR job now also runs on a dispatch so that
  landing is released without a further push. A pin bump is no longer a ball.
  [bl-5866]

## [0.0.16](https://github.com/mudbungie/litany/compare/litany-v0.0.15...litany-v0.0.16) - 2026-11-17

- Pin brazen `=0.0.21` (brazen bl-0839): the adapter's provider rows gain
  `header_commands`, a header whose value is the trimmed stdout of an operator
  command run per request, with the same-named `beta_headers` entry as the
  fallback. A brazen config carrying the key is a parse error to every earlier
  pin, so a host that wants it needs this one. Nothing litany sends changes.
  The pin also carries brazen's `rustix` 1.1.6 bump (RUSTSEC-2026-0486). [bl-5491]

- Add `litany model <ws> <agent> [<provider> <model> [--effort L] [--priority] | --clear]`,
  the per-agent model override: a standing mark `refs/litany/model/<agent>`
  carrying a role-assignment blob that resolution overlays on the agent's
  role entry at every step boundary — `tools`, `max_output_tokens`, soul,
  manifest and workflow keep following the lineage, and the mark does not
  descend to children. Bare, the verb reads the binding in force. Each
  step's `meta.json` records the mark it ran under as `model_mark`. Closes
  the operator report that a model pick made from one conversation moved
  every conversation on the workspace (ARCH §4.3 *The model mark*). [bl-246f]

## [0.0.15](https://github.com/mudbungie/litany/compare/litany-v0.0.14...litany-v0.0.15) - 2026-10-23

- Run `notify_ui` and `mark_abandoned` at a child's return and at a gating
  child's verdict, marking the dispatcher: the injection watcher's natural
  landing (`guard_injected: [notify_ui, land_response(guard)]`) now executes
  instead of being declined; a mark touches the result not at all, exactly as
  the hold does (`docs/DESIGN_PROCEDURES.md` §7). [bl-ef78]
- Record on every procedure child's dispatch commit the binding that fired
  it: `run_procedure` writes the trailer `Procedure: <event>`, so a reader of
  the tree tells a titler, compactor or verifier from a subagent a model asked
  for; the subject grammar `dispatch: <role> [<id>]` does not move (ARCH §2.5).
  [bl-2854]

## [0.0.14](https://github.com/mudbungie/litany/compare/litany-v0.0.13...litany-v0.0.14) - 2026-10-22

- Pin brazen `=0.0.19` (brazen bl-6feb): the adapter's built-in provider rows
  are presets, and a run with no `--provider` reaches only the routing table —
  rows named in the workspace config plus presets a credential resolves for.
  litany always names the role's row, so nothing it sends changes; what does
  change is the refusal a workspace with no routable row gets back from the
  adapter: exit 78 "no provider resolved" where it was 77 "no credential for
  provider". A local Ollama row is no longer in that table unasked — a
  `[[provider]] name = "ollama"` line in the brazen config puts it there. [bl-cdcb]

## [0.0.13](https://github.com/mudbungie/litany/compare/litany-v0.0.12...litany-v0.0.13) - 2026-09-06

- Make a tool call and its result one unit for every cut, and refuse to send an
  orphan. A compaction point is an arbitrary commit while a tool window spans
  several — the model entry commits before any tool runs, each result as its
  tool returns — so the §2.7 span sweep took a `tool_use` out of the base and
  left its `tool_result` replaying on top: a history every provider refuses
  ("tool_result without tool_use"; "No tool call found for function call output
  with call_id …") on every later prompt, which killed three live compactor
  conversations outright. The sweep now stops at the last settled boundary (the
  same tail the fork prune already deleted from the compactor's tree), and
  assembly drops an orphan `tool_result` a past cut already made, recording the
  ids in the step's `meta.json` as `dropped_orphans` so a wedged branch revives
  at its next prompt instead of dying at every one. [bl-2d93]

## [0.0.12](https://github.com/mudbungie/litany/compare/litany-v0.0.11...litany-v0.0.12) - 2026-09-06

- Pin brazen `=0.0.18` and hand every model call the agent id as its canonical
  `cache_key`, the prompt-cache routing key the OpenAI dialects project to
  `prompt_cache_key` — a byte-identical append-only resend read back zero cached
  tokens without one. [bl-6961]

- Make a cut tool result recoverable: the §3.3 bounded projection's marker now
  mints a continuation address into the calling agent's own diagnostic capture
  (`steps/<agent-id>/<NNN>/tools/<tool-id>/output.json#<stream>@<offset>`) and
  names the new `read_tool_output` built-in, which pages that stream from that
  offset — 4 KiB at a time, each page naming the next address until the end.
  No index, no database and no new file: the address is the record path plus an
  offset, and an address naming another agent is refused by name, so the domain
  bound is structural. ARCH §2.3 / §3.3 and `docs/DESIGN_CONTEXT_ECONOMY.md` §7
  amended: `output.json` is read at runtime in exactly one place, by a tool call
  an agent makes about its own capture, and never on the assembly path.
  [bl-9a6e]
- **a subtraction from the declared surface no longer breaks the prompt cache on its own account: it is held until a miss is being paid anyway.** Provider caching reads the request in cache order — tools, system, messages — and every byte ahead of the transcript tail that moves re-bills everything behind it. Between two steps of one agent the tools array moved for reasons nobody chose to pay for: a host retiring a tool it had injected (yog's `clients unload`), a followed config edit that only narrowed a grant. Each is a subtraction the model loses nothing by not hearing about yet — a call into a retired name is refused in band exactly as before — and each cost a full rebuild at the step it landed. **The invariant, now in ARCH §5.5: a prefix edit is applied only at a boundary that already invalidates the prefix.** The request keeps sending the array the previous step sent, byte for byte, until the model, the system slot or the first wire message moves for some other reason — a config edit, a retarget, a compaction landing — and then the current composition goes out whole with the subtraction riding it. An addition is never held: the array is re-sent whole and carries every pending subtraction with it. **The queue's home is the previous step's own `request.json`** — the recorded fact of what the adapter was handed, the discipline `meta.json` keeps — read back at the next step and nowhere else, so there is no second tree path, no boundary flag on the executor and no list of boundary kinds to keep in step with the acts that make them; §5.1 names the read as one recorded fact beside the one input, since every byte a held array carries was composed from a tree at some earlier step. §5.5 also classifies every prefix edit the harness can make — stable, paid miss, or held — and states what stays unavoidable: a mid-run `load_skill` still inserts into the body and re-bills from its position until a landing (the anchoring that would make it an append is bl-70d2), and a config edit that moves the soul, the model or the descriptor cut is a paid miss by ruling, because a revoke that waited for a compaction would not be a revoke. On the provider side brazen places the Anthropic breakpoints as policy with no canonical knob and sends no `prompt_cache_key` on the OpenAI dialects, which is the round-2 comparator's bill — ~13 k cached tokens on every claude step, 0 on gpt steps 3 and 4, over the same byte-identical ladder — so that field is brazen bl-8b47 and litany's half is the agent id it will hand over. The measurement is `src/prompt/tests/prefix_ladder.rs`: four steps, the host retiring a tool after the second and the soul edited during the third, asserting the bytes shared with the previous request in cache order never shrink except at the declared boundary, where the retirement lands. `docs/DESIGN_CONTEXT_ECONOMY.md` §11 and `docs/DESIGN_TOOL_INJECTION.md` §4 carry it [bl-b902]
- **plan mode's whole-conversation form no longer costs a `litany config` pass: `litany prompt --role <name>` and `litany retarget --role <name>`.** bl-5afc shipped plan mode as a lineage and recorded an asymmetry in ARCH §6 rather than dressing it up — the *delegated* form (`dispatch(planner)`) worked in a stock workspace, while putting the operator's **own** conversation under the planner's grant meant authoring a `plan` lineage per workspace whose two edits are copies of what the lineage already carries (`roles.worker.tools` set to `roles.planner.tools`, `souls/worker.md` replaced by `souls/planner.md`). That is a lineage authored to restate a config commit, per workspace, forever, and the same section named the fix and declined to file it: *"A root that resolved a named role would collapse the two, and that is a change to `litany prompt`'s surface."* This is that change. A root is now born on the role its start names, resolved through the ordinary path from the **same** config commit the fork chooses — the same `souls/<role>.md`, the same `providers.yaml` assignment, the same `tools:` grant — with `worker` as the omitted default and its one home at `prompt::WORKER_ROLE`. A role the governing commit does not declare, or declares without a soul, is refused *by that resolution*, which runs before the fork, so a decline leaves no branch, ref or worktree and no second validity check exists to disagree with it. **No new fact is stored anywhere**, because the role's home already existed: the dispatch commit subject. A root's is now minted in the one spelling every dispatch commit carries, `dispatch: <role> [<id>]`, child and root alike — the default written rather than omitted, so `--role` is an input to the general path and not a second shape; the pre-bl-946c root spelling `step 001: dispatch [<id>]` is read and never written, matched by the same `role::founding_pattern` the checkpoint clock and the retarget landing already share, and derives as the worker default it always did. **A running conversation moves by the landing that already existed.** `litany retarget` re-mints the branch's dispatch commit, so settling a role is one field of that mint: the subject is now composed from the grant instead of copied verbatim, which restates the same fact when the role is unchanged and *is* the change when it is not, while the re-mint re-pins `souls/<role>.md` and re-cuts `descriptions/**` to the new grant exactly as a change of lineage does. `--role` writes a second mark, `refs/litany/role/<agent-id>` — a blob, the `cwd` mark's value-carrying shape — beside the config one; two refs and not one field because they are orthogonal facts of different shapes, either may stand alone, and an absent one reads as *unchanged*, so a role-only retarget re-forks onto the commit already governing and accepting a plan is `--role worker` back on the same lineage. A `plan` lineage stays lawful and now means what only it can: a different model, assembly or workflow, composing with `--role` in one act. `role::validate` gains `against`, the check asked of a commit the caller already holds, and its declines name the **subject** the config will govern rather than assuming a child, so a retarget speaks of the agent that is moving. ARCH §2.2, §2.3, §4.3 and §6, the README's plan-mode and retarget sections and `docs/USER_STORIES.md` carry it; `src/e2e/prompt_role.rs` is the end-to-end beat — a root born on `planner` carries the planner soul, the planner grant and nothing of the worker's. Two files crossed the per-file cap on the way past and split along the seams they already had: `src/prompt/retarget/mod.rs` sheds the verb's pre-flight and the `Marks` it answers with to `retarget/preflight.rs`, leaving the root the boundary landing it names; and `src/prompt/error.rs`, which sat exactly on the cap, becomes `error/mod.rs` + `error/kinds.rs` — the split is between the vocabulary and its derivations and never within it, because a **flat** taxonomy is what that module's own first paragraph asserts, so nesting a sub-enum for the §4.4 adapter family was refused rather than taken [bl-946c]

- **plan mode, built out of what was already here: a `planner` role and a config lineage.** Both comparators ship a plan mode as a first-class one-keystroke state and litany had nothing to reach for, while the reading that it *did* — `gate_return_on` plus the declared-but-unbound reviewer — turns out not to be the same feature at all. That binding holds a **child's return** until a **model verifier** approves it: a different subject (someone else's finished work, not this agent's next act), a different judge (a role, not the operator) and a different moment (after the work, not before it). Nor can the workflow mark express it, since the mark moves exactly `workflow.yaml`'s contents and can move a compaction clock but never a grant. What actually holds an agent back from acting is its **grant**, and a grant is a fact of the governing config commit — so plan mode is a **lineage**, entered with `litany prompt --config plan` at birth or `litany retarget --config plan` mid-conversation, and **accepted by the retarget back**: `--config default` plus a message saying to proceed, with the agent keeping its branch, its transcript and the plan it wrote. No accept verb, no mode flag, no stored approval; the record is the retarget mark and the message, both already on disk. What ships is the role, **declared and unbound** on the reviewer's precedent — a `providers.yaml` row granting `[load_skill, read_file, search_history]`, `template/souls/planner.md`, and a `manifest.yaml` entry — so it costs an install that never uses it nothing and adopting it is a config edit rather than an authoring act. The grant is the confinement and the confinement is the role: no `apply_patch`, no `python`, no `remember`, no `dispatch`, no `message`, and **no `bash`**, which is the trade stated rather than hidden — without a shell a planner reads by path instead of by `grep`, and granting one would swap a claim that *holds* for one that merely *asks*, since a shell is not confinable by a grant. Two seats reach it and one needs no configuration at all: any agent granted `dispatch` can `dispatch(planner)` in a stock workspace today, while putting the operator's *own* conversation in plan mode needs the lineage, because a root always resolves `worker` and nothing configurable moves that. That asymmetry is recorded as the honest state of the tree rather than dressed up as a design. ARCH §6 *Plan mode is a lineage* and a README section carry it; `install::tests::planner_role` pins the grant, the soul's claims, the manifest entry, and that nothing shipped binds the role [bl-5afc]

- **every release PR left a permanently red `CI / pull_request` run behind it.** The run is created when the release PR opens, never starts a job — GitHub does not run workflows for events `GITHUB_TOKEN` triggers, and this repository holds no secrets at all — and flips from `action_required` to `failure` with **zero jobs** the moment the merged head branch is deleted. Thirty such runs had accumulated, one per release PR the repository has ever had; the workflow header already counted them and said they gate nothing, but what it did not say is that each is also a standing red beside the real ones. The merge step now collects them on its way past, guarded on **zero jobs and nothing else** — which makes the sweep self-retiring: set `RELEASE_PLZ_TOKEN` and the runs execute for real, and the step stops matching anything. Swept from thrall bl-f3f2, the same edit; yog and brazen do not have the shape, because a PAT authors their release PRs and those runs execute and pass [bl-4c65]
- **something ships bounded: `max_depth: 5`, and nothing else.** `template/workflow.yaml` declared no `budgets:` block at all, so a workspace born from it was unbounded in tokens, in wall *and* in depth — in a system whose central verb is "dispatch a child", where a parent never blocks, a child may dispatch its own children, and stopping a parent does not cascade. The 2026-08-16 operator ruling that took the block out is about **spend**, and it stands: a whole-tree ceiling binds far earlier than its number reads, because a root and its whole descent share one allowance, so 3600 wall seconds ended trees that were working and raising the number only moves the cliff. `max_depth` went out with the two spend ceilings rather than being judged on its own — ARCH §6 said so in its own words, *"`max_depth` goes with the other two despite not being a spend ceiling … the ruling removes it with the rest rather than holding it back"* — and that is what moves here. Depth is not a spend judgement but the tree's **only** prohibition on growth, and unlike a token or wall cap it cannot cut off legitimate long work: a conversation that is working correctly never approaches it, because approaching it is a matter of how many times work has been delegated, not of how long it takes. Five is a root plus five levels of delegation, against the two or three real fleets exhibit; the headroom is deliberate, because the fork gate makes no distinction between a dispatch the model asked for and one the workflow ran, so an agent sitting **at** `max_depth` cannot fork a compactor either and steps on uncompacted — the band that cannot compact should be a band nothing ordinarily reaches. Still severable in the strict sense: deleting the two lines restores the unbounded shape, config deleted and no code path touched, and there is no compiled-in fallback number anywhere. Already severed for one consumer — yog strips any top-level `budgets:` block from every workspace it manages at every start (yog bl-56af), since a seat holds a dollar ceiling at a conversation's birth and an operator at the board — so this default binds the plain-`litany` operator whose fleet nobody is watching, which is whose fleet the ball was filed about. A bound on the fanned and fleeted paths specifically stays a yog question. ARCH §6, the `dispatch` skill and the pin in `config::tests::workflow_yaml` carry it, the pin asserting both directions: depth present, neither spend ceiling [bl-c701]
- **a step record names the provider row it ran through.** `meta.json` gains `provider` beside `config_commit` and `workflow_commit`: verbatim the string the harness hands `bz --provider` for that step's model call. The model id was already on disk in `request.json`, and a model id does not price a step on its own — the same id costs nothing marginal through a subscription row and list price through an API-key row, so what a step's tokens cost is a fact about the pair `(provider row, model)`, and the row was the half no reader could recover: it is the role's `provider:` resolved from the followed config commit, which follow-the-tip lets advance out from under any later re-read. **Recorded, never computed** (ARCH §2.3), the same discipline the two shas already carry — the fact the adapter was *invoked with*, not a re-resolution — and grows-only serde, so every `meta.json` written before the field reads back `None` rather than failing to parse. **Policy-blind**: litany learns no rate, sums nothing new, and the §6 budget derivation is untouched; pricing is the reader's question (the ask is yog's, VISION §6 item 8). `src/prompt/step.rs` was one line under the per-file cap, so the record's *shape* — the struct, its provenance rationale and its round-trip — splits out to `src/prompt/step/meta.rs`, leaving the module its own subject: the step's on-disk layout and the derivations over it. ARCH §2.3 carries the field in both the tree listing and the step-record prose [bl-4c1c]
- **`read_file` says which lines it gave you.** Since bl-ce09 every tool stream is bounded to 2 KiB of head and 2 KiB of tail, so an ordinary source file read whole is cut in the middle and the model is handed a marker instead. `docs/DESIGN_CONTEXT_ECONOMY.md` §7.1 priced that trade and named the remedy — "re-reading a named range costs one cheap tool call" — and the word doing the work there was *named*: a cut result states the byte and line counts of what was captured, never **which lines the model was given**, so the gap's bounds had to be invented and the observed behaviour was the same file re-read with widening `sed -n 'A,Bp'` guesses, paying exactly the round trips the bound exists to save. `read_file` now takes an optional `offset` and `limit` in lines, and — ranged or not — every result writes one line under the stderr marker: `read_file: 200 of 843 lines from offset 1; continue with offset 201`. One shape for every case, because a whole-file read *is* the ranged read with empty inputs, with the continuation clause present exactly when lines remain; an `offset` past the end is an ordinary answer (`0 of 843 lines from offset 900`) and a zero in either field is declined by name. Three things it deliberately is not: not a change to stdout, which stays the file's bytes verbatim so a patch authored against them still matches; not a lift of the 1 MiB refusal, which is a cap on the FILE and not on the window, leaving `docs/DESIGN_CONTEXT_ECONOMY.md` §7's other gap open and `bash` the path for a file that large; and not a new built-in, so `docs/DESIGN_CODE_EXECUTION.md` §7's refusal of new file/search/list/write tools stands. That document's corpus row flips from HAVE-via-`bash` to ADD with the reasoning beside it (§3.1) — the premise it was refused under, that `sed` already expresses a range, was written before the bound that made the range unknowable [bl-cbe0]
- **`docs/DESIGN_MCP_BRIDGE.md` §10 — under the four-component suite, the deployment that owns the bridge is the foot.** §1 ruled the bridge deployment-owned and located it nowhere; the suite has since said where a deployment executes anything, and it is thrall. The `litany-tool-<name>` slot §0 verified still resolves under a bare litany deployment and §1 still stands there, but under yog it is a binary nothing forks — the router is total and the driver keeps no local executor — so the mechanism carries over one layer down into thrall's own `docs/DESIGN.md` §6, verbatim: the pin, the per-invocation server lifetime, stdio-only transport, credentials in the bridge, one name per tool. The acceptance story is replaced with a `mcp-server-fetch` round trip that needs no workspace credential, and the pass criterion keeps its shape: litany's diff is empty. No litany code moved [bl-795c]
- **the skill census reads `active` off one derivation for both owners, and names the exemption that used to hide inside it: `claimed`.** A census of a live workspace put `bash pool active -` two rows above a workspace skill's `workspace unused -`: identical evidence in the LAST USE column, opposite verdicts in STATE, and nothing in the table to account for the difference. The verdicts happened to be right and were right for a reason the row could not show — a pool built-in is *granted*, never elected, so `load_skill` never adds `skills/bash/` to an agent branch and no walk of those branches can ever date its use, while §5 exempted it from `unused` because its description composes on every model call. With nine of the ten rows pooled, both date columns were constants over nine of them and the ordering the verb exists to give — oldest-used first, never-used first — was meaningless there with nothing saying why. `active` now means a living `agents/*` branch loaded it **and nothing else**, whichever home owns it, so the state and the LAST USE column can never disagree; the exemption becomes its own word, `claimed`, which says the row is not idle *and* is not evidence of use. No new query and no new stored fact: the same `tool_claimed` predicate that fed the old `||` now feeds its own arm, and the refused alternative — counting a pool tool's calls out of the transcript, where each one is committed — would have been a second and more expensive derivation of a *different* fact (invocation, not election), refused for the reason §5 refuses a usage counter. `src/skill/census.rs` split at the per-file cap on the way past, on the seam it already had: the derivation stays, the table moves to `src/skill/census/render.rs` with the column vocabulary it prints. The beat is written as the defect (`a_tool_claimed_pool_skill_is_claimed_not_active`) beside the invariant it establishes (`active_is_exactly_the_rows_that_carry_a_use`, asserted over every row the census yields). README, ARCH §3.3, `docs/TAXONOMY.md` §3 and `docs/DESIGN_LEARNING_LOOP.md` §5 carry it [bl-4a4a]
- **the standalone `litany` and `bz` on a box now reconcile themselves: `make deploy-local`.** After the round-1 wave the four SERVICE components upgrade hourly from the sparse index; the two CLIs did not, and a live workstation was measured at `litany 0.0.4 (brazen 0.0.6)` beside a hand-installed `bz 0.0.17` — six releases behind, and a pair in which the load-time guard (ARCH §4.4) refuses every prompt, on a box whose in-process engine was healthy. Nothing SERVES from these binaries, which is why this is p3; what goes stale is the tool an operator or an agent reaches for at a prompt, and a CLI six releases behind the library doing the same work in the same process is a debugging surface that lies. `make deploy-local` seats a user timer (`scripts/deploy/seat.sh`, `litany-update{,.service,.timer}`) that installs the newest **live** release — yanked versions filtered in the reconciler rather than left to cargo, which is what makes a yank the rollback lever, since `cargo install` refuses to go backwards without an explicit `--version --force` — and then the `bz` that release names. **The pin is not restated anywhere new.** A box with no checkout cannot read `Cargo.toml`'s `brazen = "="` line, so the reconciler reads it through the binary it just installed: `litany --version` prints `litany <v> (brazen <pin>)`, which is the same line by a third reading beside `BRAZEN_PIN`'s `sed` and the guard's `include_str!`. That is also why the adapter arm runs on **every** tick and not only after an upgrade — the sighting above is a box where litany did not move and `bz` still had to. Two design questions the ball asked are settled rather than deferred: the reconciler writes exactly the two paths `make install` and `make install-bz` write, so a box never holds two of either binary and no `PATH` order decides which one is reached, with last-writer-wins between the checkout and the release and `litany --version` as the one gesture that names the pair; and there is no remote carrier and no host list, because a CLI's box is the one somebody is sitting at and it cannot ssh to itself, so a second box is three `scp`s rather than an edit here. It is **not a fourth copy of the engine's reconciler**: there is no unit to restart, no invocation to defer to and no era fence (the `litany` name has carried one program for its whole published life), which is what leaves it half the length of the ones it is founded on. `make deploy-selftest` is its regression half and a step of `lint`: eight cases driving the shipped file under fake `curl`/`cargo` shims in a scratch `HOME`, half asserting an install with its exact argument vector and half asserting `cargo` was never invoked at all [bl-8cfd]

## [0.0.11](https://github.com/mudbungie/litany/compare/litany-v0.0.10...litany-v0.0.11) - 2026-09-06

- **the brazen pin moves on to `=0.0.17`, and every one of the three deliveries it carries is bz's own — the harness links nothing new.** 0.0.15 (brazen bl-ee04) lets the built-in `openai-chatgpt` row **borrow** the Codex CLI's sign-in: the row gained an ambient source, so a box where `codex` is signed in no longer refuses every ChatGPT request behind a stale `bz --login` token, and `CredSource::Borrowed` now carries the **locator** it was read from so a message about borrowed state can name the file an operator can act on. A borrowed credential is read-only in every arm — never refreshed, rewritten, or copied into brazen's own store. 0.0.16 (brazen bl-0f80) consumes `stream_options` at the `bz --serve` ingress edge instead of 400ing on it, and 0.0.17 (brazen bl-e809) makes `bz --provider <row> --serve` pin the listener — reaching an OAuth row that shares a vendor family with a keyless one, which no inbound model string can name — and makes every credential refusal name its own row. **All three are the adapter's own process**, and litany drives `bz` one way only — `bz --json --provider <row>` per attempt, over the pipe contract (ARCH §4.4) — so the ingress half is unreachable from here and the credential half is exactly the material the harness never sees (ARCH §4.1). The linked crate's public surface is **unchanged across v0.0.14..v0.0.17** (the one `src/lib.rs` edit adds a private `mod jwt`), so no canonical type, no `ErrorKind`, and no `Usage` key moves, and the three window shipped-state notes (ARCH §4.2, bl-4c64/bl-d21b) survive untouched — none of these three deliveries gives a shipped row a served window, which is the one change they said would flip the default. **One doc truth does move, and it is the reason bl-e809 is in this bullet at all.** `Error::AdapterAuth` was written to substitute the row into brazen's `bz --login --provider <id>` placeholder, on the stated grounds that "the row id is exactly what it cannot supply"; brazen now supplies it, so that sentence is false on the pinned tree. The variant stays, because what it adds is the half brazen still cannot state — the env-var route, `bz --list-providers`, and *which* row a role is bound to and where an operator edits that binding — and its doc comment and the README's rendered example now say so, the example carrying brazen's new wording (it now says *no credential for provider `anthropic`* where it said *for this provider*) and the note that the row is named twice because two layers know it for two reasons. The pin's one home is unchanged: `Cargo.toml`'s `brazen = "="` line, from which `BRAZEN_PIN`, the load-time version guard, `litany --version` and the e2e adapter cache (`$XDG_CACHE_HOME/litany/bz/0.0.17/bin/bz`, a cache miss and nothing else) all derive. No code moved [bl-97c4]
- **the agent-name mint states what it needs from a consumer that injects its own RNG: per-creation entropy.** `mint` is a pure function of one draw and one occupied set, and that purity was documented as a guarantee ("same RNG state and same occupied set, same name") with nothing said about what it demands of the caller — so a consumer read it as a promise and seeded `SplitMix64` from a hash of a unix-**seconds** timestamp. Three conversations started in one second on one workspace were then all minted one name, and every verb that takes a name refused the pair as ambiguous, leaving the operator a handle that addressed neither (litany bl-8fe8; the seed is yog's and is fixed there, yog bl-d88f). Nothing downstream could have caught it: two creators racing inside one grain of a coarse seed both scan the living names *before* either has committed a `name` blob, so their occupied sets are equal too and `require_available` — the check the mint is documented as racing — sees the name free for both. The engine's own creation paths draw from `from_entropy`, nanoseconds XOR the pid, and are unaffected. What lands is the contract in the two places a consumer reads it — ARCHITECTURE §2.3 and the mint's own module docs, with `from_entropy`'s note now saying that the nanoseconds and the pid are the load-bearing part — and a beat written as the failure rather than as the property: `two_generators_seeded_from_one_wall_clock_second_mint_one_name`, because the property already read as a guarantee and that reading is what shipped the defect [bl-8fe8]
- **a message says who sent it by name, not only by id.** `dispatch`'s input schema promises a name is "the child's identity in every surface", and the surface that matters most was the only one without it: every deposit a child made was attributed by its full agent id — ~60 characters of timestamped hex — in the transcript an operator audits a cooperation by and in the context a sibling model reads back, so a root that dispatched `Speccer` and `Builder` saw neither word anywhere. The deposit frontmatter now carries `from_name:` beside `from:`, read off the `agents/*` registry at the moment of writing. `from:` is unchanged and stays the **address** — it is what the file name is namespaced by, what a reply is addressed to, and the handle that still resolves once the agent is deleted and its name recycled — while `from_name:` is the **reading**. It is present exactly when the sender wears a name: `user` is a reserved token and not an agent, so the registry is not asked about it, and an unnamed agent simply has none. Both deposit paths render it from one place, the result message's `epitaph:`/`terminal_ref:` now riding inside the same frontmatter block rather than a second copy of it. ARCH §2.11 and US-16 carry it [bl-a457]
- **an agent can record a durable fact, through one lawful door: the `remember` tool.** `facts.md` is a workspace's durable memory — pinned into every conversation started on the lineage afterwards — and its only writers were `litany config` and an accepted reviewer proposal, both the operator's. So an agent asked to remember something could not, **and nothing told it so**: on a measured drive the model spent about forty tool calls and four dispatched subagents locating the file, then wrote a shell script, exported it as `$EDITOR` and drove `litany config` behind it (bl-3c11; the escalation is yog bl-baed, refused since bl-d273). The two are one change — a refusal without a door leaves an agent with no answer at all — and this is the door: `remember` appends one paragraph to `facts.md` and **stages it as a proposal**, one config commit on `proposal/<agent-id>` that no lineage points at until `litany proposal <workspace> <agent-id> --accept`. The operator keeps the veto, the agent gets a truthful answer, and no prompt prefix moves under a running conversation. The workspace and the branch come from the §3.3 contract and never from model input, so an agent can only ever propose against its own lineage. **A second call amends the standing proposal instead of stacking on it**, which it must: a proposal is one commit parented on the followed config commit and freshness is that parent against the lineage head, so a second commit would read stale forever against a lineage that never moved — `template::authoring` gained that arm, shared with `stage_proposal`, which never meets it because a re-review is a new id. A fact already recorded writes nothing at all and comes back `already_recorded` — the routine's own declined pass, which on a first call also takes back the branch it created — and the 4096-byte cap is the routine's refusal, reaching the model verbatim while a proposal that already stood is untouched. The tool ships with its schema, its `SKILL.md` and the worker grant, so the model is *told* the door exists, which is the half the drive was missing. Two files split at the per-file cap on the way past, both on real seams: `template::git` (the `GitRunner`/`RealGit` seam, out of the module that describes what the template authors) and `tool::builtin::names` (the closed set consumers read, out of the module that performs each name). ARCH §3.3, `docs/DESIGN_CONTEXT_ECONOMY.md` §3 and `docs/DESIGN_LEARNING_LOOP.md` §3 carry it [bl-3c11]

- **two agents that message each other now stop: a reply is owed once, and being answered asks nothing.** Two named subagents told to cooperate did the work in four steps and then never stopped — each one's terminal response was deposited into the other's inbox, woke it, and produced a terminal response deposited back, at a real model call apiece. The `message` tool was called ONCE in 333 transcript rows; the tail of both transcripts is a hundred alternating rows of *Task complete.* against an empty deposit, both models having diagnosed the loop in the very responses that kept being delivered. 13.4M tokens on a finished task, reachable from the documented cooperation pattern on the first try, and neither participant could stop it from inside. The defect was not the addressing rule but its missing half: the reply was deposited at EVERY terminal event, so a plain message that had already been answered stayed the standing prompt forever (the `terminal_ref:` skip is why a return could not start the loop — and exactly why the older message under it could not end it). The floor is an invariant, not a counter: a terminal event deposits a reply only if the agent owes one, and the debt is derived from the branch's own transcript, which already carries both halves of the exchange in one sequence — everything delivered since the previous terminal response (a model entry declaring no `tool_use`, §2.5) is the window this reply answers. A **prompt** in that window asks something and so does an **own child's return** (its work-product transfer lands on this branch, so it is commissioned work arriving toward the standing answer — the same `own_result_ref` predicate the drain reads); a **foreign reply** and a **self-note** ask nothing. A branch that has never answered always owes, which is the rule over an empty window rather than a bootstrap case. Termination is then structural: every reply is funded by a delivery that is not a reply to this agent, a reply funds no reply, and only an explicit `message`, a dispatch or a child's termination creates a delivery. No verb, no flag and no new decision point — a terminal event that owes nobody is the structural no-op an operator-prompted reply already is. ARCH §2.6/§2.11 carry it; `prompt/tests/two_agent_exchange.rs` runs the exchange end to end through real `litany advance` hops and alternates to the cap on the old tree [bl-82d8]

- **a tool the history names but the role may not call is declared as not callable, in the door's own words.** The request's tools array is closed over the transcript it ships (§3.3), so a forked branch declares whatever its dispatcher used — and it declared those names with their committed description and schema, which reads as an offer. Models took it: counted across the 33 reviewer branches of one lane, `bash` was called **360 times** and refused 360 times, beside `read_file` 329, `clients` 77 and `apply_patch` 9; every compactor did the same at its first step. Each refusal is a full model round trip whose prompt is the entire inherited transcript, and it scales with the number of checkpoint dispatches, which is what the learning loop multiplies. The refusal message was correct and even explained itself; the model tried anyway, because the list it could see said the tool was there. So the composer now asks `permit::refusal` for each name the closure adds and uses **that sentence** as the entry's description, with an opaque `{"type": "object"}` schema — one home for the words, read before the call instead of after it, and no schema because a closure entry exists to make the history legible, not to describe a call. The predicate decides and not the closure: a *granted* tool that reaches the closure — granted but undescribed in this tree — answers `None` and keeps its committed definition, so "undescribed is not revoked" is untouched. `compose` takes the whole `Grant` rather than its `tools:` list, because callability is the gate's question and the gate reads all three facts, and the closure moves out to `src/prompt/dispatch/tools/history.rs` with it. One narrowing falls out: a committed schema is now read only at election, since a name the role may not call never has its file opened and one it may call was elected first. A cost fix, not a confinement one — nothing about what a role may call has changed. ARCH §3.3 carries it [bl-9c1d]
- **`litany proposal`'s SUBJECT column says what a proposal is.** The cell was `git log --format=%s` on the proposal commit, whose message is the reviewer's terminal response — so it was whatever the model opened with. On the three-proposal listing that filed this, two rows read `## Final Response` and `---`, and the one place a person triages before changing the policy every conversation in the workspace resolves told them nothing about either. The cell is now derived: the first line of the message that reads as a subject (blanks, markdown headings, fences and horizontal rules skipped), and when no line does, the paths the proposal changes — the fallback a git tool makes, and a statement of what changes, which is what a subject in a diff list is for. Nothing here judges whether prose makes a *good* subject; it only skips the lines that are not one. The reviewer soul keeps asking for a subject and now says what one looks like — a statement of what changes, not a report about the act — because asking is what produces a good subject and deriving is what keeps the listing readable when the asking did not take. `docs/DESIGN_LEARNING_LOOP.md` §3 carries it [bl-4c53]
- **`max_output_tokens:` per role, and a response cut at the cap is a named failure instead of an executed empty call.** Three symptoms of one constant. `max_tokens` was a hard-coded 4096 with no config surface: not a `workflow.yaml` key, not a `manifest.yaml` key, and — the trap — not settable from a provider row's `body_defaults` either, because brazen fills only what a request leaves absent and the canonical request always states the field, so an operator who set `body_defaults = { max_tokens = 32000 }` after reading brazen's config surface got no effect and no notice. It is the third of the harness's three token limits (the §6 whole-tree spend, the §5.2 assembled-prompt `budget_tokens`, and this one answer's ceiling) and was the only one nobody could state. It is now `max_output_tokens:` on the `providers.yaml` role assignment beside `effort:` and `priority:`, carried by follow-the-tip like both, with 4096 as the fallback whose one home moved to `dispatch::canonical` beside the request it builds — nothing ships with a ceiling set, because raising one for every workspace is an operator's decision about their own models. And what happens at the cap changed. A segment whose terminal `Finish` reason is `Length` is a **truncation, not an answer**: the last content block is cut wherever the counter reached, so a `tool_use` arrives with `input: {}` — valid JSON, complete-looking — and was committed and executed. Measured: every one of nine reviewer `apply_patch` calls in a learning-loop run landed at exactly 4096 output tokens with `input: {}`, each answered *"invalid input JSON: missing field `input`"*, and the loop staged zero proposals from 33 reviewer dispatches; it read as a feature that did not work. The text case is quieter and worse — the step simply ends, the branch is `stopped` with no failure, and the seat renders the sentence it renders for a conversation that finished. Where it did not end it retried, three consecutive steps re-emitting the same oversized edit at ~100k context each, leaving a 0-byte file. One named error at the framing seam answers all three: `Error::OutputTruncated`, raised beside the half-stream and error classes, staging never sealed, so nothing is committed and no tool runs — and deliberately **not** retried, because the request is a pure function of the branch's tree and a second attempt is cut at the same byte for a second full cost. The decline names the remedy (`max_output_tokens:`) and where the evidence is. `model_call` splits at the seam its own doc named — the retry loop stays, the per-attempt stream read and its framing classification move to `model_call/attempt.rs`. ARCH §4.3 and §2.10 carry it; `schemas/providers.json` regenerated [bl-155f bl-a928 bl-ecf9]
- **the shipped context-economy numbers: 2 KiB + 2 KiB per tool stream, a compaction clock at 60 commits, an 8 KiB extract.** Two shipped values met badly. `tool_output: 16384/16384` is ~8,000 tokens for ONE tool result, and `compaction.intermediate.n: 20` is a compactor about every ten steps, so an ordinary conversation compacted several times and spent millions of tokens: measured on a four-ball store, the goal "write a status report of the open balls" put 7,684 bytes of `--help` and 32,985 bytes of one `find` into its transcript essentially whole and finished after six compactor children and 2,607,869 tokens; a second conversation reading a repository reached 122,000 prompt tokens by its eighth step on `cat` output alone. The same goals under `claude -p` and `codex exec` compacted zero times, and codex finished the status report on 51,733 tokens total. The numbers move together because the clock counts commits and what a commit COSTS is the bound: at 4 KiB a result is ~1,000 tokens and a `--help` / `ls -la` / `git status` / test summary lands whole or lands with its two useful ends and a marker between them, and at 60 commits — about thirty steps — a tool-heavy span is tens of thousands of prompt tokens, inside every shipped model's window. The rule they are chosen under is stated where they live: the shipped value is what an ORDINARY conversation pays on every step for the rest of its life, so an ordinary conversation should finish without compacting once and a long one should compact rarely rather than continuously. The cost is priced rather than hidden — a source file read whole is now cut in the middle, and the marker naming the full record's path plus a `sed -n` re-read is the intended answer, because carrying every whole file forever costs every later step. `extract_bytes` moved for its own reason: since bl-2071 the landing sweeps the span itself, so the extract now fills toward its cap and stays in context until its summary is shed. Both shipped workflows carry the same numbers (the learning loop is held equal to the template outside its `events:` block), and a new test pins all four — a severable default nothing asserts is one the next edit moves in silence. `docs/DESIGN_CONTEXT_ECONOMY.md` §7.1 and ARCH §6's example carry it; the two window-trigger shipped-state notes stop restating `n` at all, which is how the last copy went stale [bl-ce09]
- **`apply_patch` says which directory it acted in, on both answers.** There has only ever been one root — the calling agent's working directory, which `bash`, `read_file` and `apply_patch` all stand in and only the `cd` tool moves — but nothing stated it, and a `cd` *inside* a `bash` command moves that one command's shell and dies with it. A conversation whose goal named a project directory in prose therefore had `bash` obeying the prose and `apply_patch` writing into the worktree, with both results silent about where: the add reported `{"path":"REPORT.md","op":"add"}` and the next `rm` of that name found nothing, so the model concluded its own patch syntax was at fault and spent 4,060,308 tokens and three compactors failing to reconcile the two. The success report now carries `root`, and an apply decline states the working directory after its reason — one statement around the whole decline rather than a path threaded through nine variants, because the failure is never about which path, it is about which root. ARCH §3.3 carries it [bl-13e2]
- **a reviewer forked reviewers: the compaction-eligible set excludes the CLASS the harness mints, not the one role it was written for.** bl-a9eb closed a runaway by ruling that a compactor is never a compaction subject, and one role later the identical defect returned under a different name: a **reviewer** forks at the same compaction point with the same inherited transcript, takes its own steps, crosses its own `every_n_commits` boundary, and its `worker_flush` mints a compactor *and* a reviewer — each doing the same, with no depth term and no base case. Measured on a seeded `workflows/learning-loop.yaml` from one ordinary question: 15 conversation branches five levels deep, 51 workspace agent branches, 4,530,297 tokens in four minutes, and `n: 20` only slower than `n: 6` rather than finite (`budgets.max_depth` is the sole other bound, and yog strips the budgets block at every start). The fix is the invariant restated at the class — **machinery is never the subject of machinery** — with one home for the class rather than a second role name to remember: `src/prompt/procedure.rs`'s `checkpoint_goal(role)` hands back the boilerplate goal builder as a function value for a role the harness mints at a checkpoint and `None` for every other, `is_checkpoint_child` is that same `match` asked for presence, and the two readers of it are the flush (which may dispatch exactly those roles, declining any other loudly) and the eligibility predicate (which excludes exactly those). `CheckpointState::is_compactor` becomes `is_checkpoint_child` and `execute_flush` loses its own `compactor`/`reviewer` arms, so a role added to the loop leaves the subject set in the same edit — which is what keeps a future role from recurring this a third time. ARCH §2.7 and `docs/DESIGN_LEARNING_LOOP.md` §2 carry it; `flush_reviewer.rs::a_reviewer_branch_dispatches_nothing_at_its_own_boundary` is the cascade in miniature, failing on the old tree with four branches where two belong [bl-08b4]
- **a landed compaction now reclaims the span it summarized.** Nothing removed a transcript entry except a model calling `mark_for_deletion` on it, and `souls/compactor.md` named exactly one deletion — the superseded prior summary. Measured on a 94-commit conversation: four checkpoints fired, all four landed a compaction base, and the two `mark_for_deletion` calls made across the whole run both named a summary; not one transcript entry was ever nominated. The branch's own prompt went 8,021 → 90,940 tokens across the four landings, monotone, never dropping at a checkpoint — the feature was inert *and* expensive, since each checkpoint spends a model dispatch carrying the whole inherited transcript. The fix is the missing reframe, not a stronger paragraph in the soul: *which* entries a summary replaces is not a judgement, it is the span, and the span is already derived from git. So the landing sweeps every `messages/**` path in the tree at the compaction point out of the base, save the branch's dispatch entry — whenever the pass wrote a summary, and conditional on nothing else, because the summary is what stands in for the span. The retained tail needs no rule of its own: `keep_recent` / `keep_recent_tokens` move the compaction point back and only the point's tree is read. The dispatch entry is spared through the predicate that already refuses to shed it, so the sweep and the nomination gate share that fact instead of each spelling it. `mark_for_deletion` keeps the two nominations that *are* judgements — a superseded work product, an earlier pass's summary — and the soul says so. Deletion-only stays structural: the sweep widens no toolset and is a pure function of git, exactly as the base commit and the extract are, and what it removes stays whole on the soft archive that `search_history` reads. The extract improves for free, since it derives from what left context and that is now the span rather than whatever a model happened to name. Pinned by measuring the assembled wire history before and after a landing whose compactor nominated nothing at all and requiring the second to be smaller — the arm the shipped mechanism could not have passed. `docs/DESIGN_CONTEXT_ECONOMY.md` §5.5, ARCH §2.7, PRINCIPLES and TAXONOMY carry it [bl-2071]
- **a step can no longer advance the config lineage its own conversation runs on.** `litany config` and `litany proposal --accept` are the only two acts that move a `config/*` branch, and the learning loop's whole veto rests on both being the operator's — but nothing enforced it. `litany config` sits on every agent's PATH and hands a checkout to `$EDITOR`, so an agent with the shipped `bash` grant wrote a script, exported it as `$EDITOR` and advanced the lineage holding its own soul, its own grant, its own model row and its own `facts.md`. Observed on a live drive, not theorized (yog bl-baed, round-1 triage ruling 3). Both verbs now refuse when `LITANY_TOOL_ID` is set — the marker every tool invocation already carries (ARCH §3.3, bl-e8d7), present exactly when a process is a tool invocation of a running step, so nothing new is signalled and no flag is added. The refusal stands **first** in each verb, ahead of the root resolution and the transient checkout, so a refused call materializes nothing and reads no ref; and it **names the lawful route** rather than only saying no, because a step that wants the lineage changed has a place to ask: stage a proposal, and `litany proposal <workspace>` is where the operator reads and accepts it. Reading is not refused — the bare listing, an id's show and `--reject` stay open to a step, since reading is nobody's risk and a rejection deletes a branch no lineage points at. The marker reaches the guard on the binding seam (`cmd::Fx.tool_id`, beside `conv_branch`) rather than through `std::env::var_os` inside the verb, for the bl-b5b1 reason: the environment is per-process and the test binary runs its beats in threads. **The linked binding's `Fx` gains one field**, which a consumer must fill. ARCH §3.3 and `docs/DESIGN_LEARNING_LOOP.md` §3 carry it [bl-d273]

- **a stop takes the subtree; the cascade is the stop, not an option on it.** A bare `litany stop` signalled one executor and left every descendant driving, on the argument that parent and child are separate agents and an orphaned child would revive its stopped parent on its return deposit. That argument named its own refutation: a child's `final-response` return *revives its dispatcher* (ARCH §2.11 pin 2), so the conversations an operator stops — the ones with children — went `stopped` for one poll and were spending again seconds later, 796,522 tokens after the stop reported `ok`, reproduced on two conversations in two workspaces. A control that reports success and holds nothing is worse than a refusal, because the operator's next act after a successful stop is to walk away. So `collect_inbox_dirs` walks the `<agent>-` prefix unconditionally and the reach is no longer a mode: `stop::run` and `stop::cli_run` lose their `stop_children` parameter, and there is no arm left that returns the agent alone. The reach stays an *enumerated* CLI-level walk — one discovered, vetted pgid per executor — and never a kernel group crossing the agent boundary, which is what the retired no-setpgid rule got wrong. `--stop-children` still parses and changes nothing: the boundary above litany spells the word, and a verb does not break its callers to retire one. `litany delete --children` keeps its opt-in on purpose, the acts differing in kind — a stop is recoverable, a delete is not. One residual is priced rather than policed: a descendant already inside its terminal tail when the signal lands completes its deposit and its recipient-side launch, one generation funded by work already finished. ARCH §2.5/§2.9, README and US-16 carry it [bl-3114]
- **`apply_patch` names the cause when a file gets two `*** Update File:` headers.** Writing one header per hunk is a reasonable misreading of a format whose hunks are separated by `@@`, and it was 2 of 3 first-patch attempts by the shipped worker model on two unrelated projects — each losing a step to a refusal that described a section the model does not believe it wrote. A repeat directly under the first header closes an empty section, so the answer was `update of <path> has no hunks`: true, and about the wrong line. A repeat *after* real hunks parsed twice and came back as `<path> appears in more than one file operation`, which names the collision and not the cause. The envelope's headers are now read once before the section walk — a header is unambiguous at column 0, since every body line carries a `+`, `-`, ` ` or `@@` prefix — and a path opened twice is refused as what it is, with the repair in the same sentence: one header per file, hunks separated by `@@`. ARCH §3.3 and the tool's own input schema carry it [bl-517e]
- **the seeded learning-loop workflow stops telling the operator its one added action does nothing.** The comment above `reviewer_return:` in `workflows/learning-loop.yaml` read "Vocabulary today — the action parses and the interpreter declines it until its landing ships", and that landing shipped in bl-5b62: `stage_proposal` mints the proposal, `litany proposal <ws> <id> --accept` fast-forwards the lineage onto it, and a whole loop was driven end to end. This is the file an operator reads to decide whether to adopt the feature and the answer to "how do I get the learning loop", so the one document whose job is to make adoption a config edit was arguing against it. The same stale claim stood in two doc comments — `Action::StageProposal`'s "Vocabulary only today" and `prompt::reviewer`'s "Until that action ships" — and all three now name the landing instead. Held by a phrase-level guard beside the asset's other pinned facts: the shipped text may not carry "Vocabulary today", "interpreter declines" or "until its landing ships", which is false by construction because `workflow_vocabulary.rs` already proves every action a shipped workflow binds is one the §6 interpreter performs [bl-bc51]
- **the changelog guard stops exempting the promotion landing by a phrase in its subject.** `tests/changelog_completeness.rs` let `make promote-changelog`'s commit through on `subject.contains("release prep:")`, and a delivery subject is the ball's TITLE squashed by `bl close` — nobody types it to a convention. bl-0644 performed exactly that act under the title *"promote the accumulated [Unreleased] section to 0.0.10, the version the open release PR proposes"*, the exemption missed, and the guard then demanded a bullet the changelog header says must not be written ("noise in the very release notes it is promoting") — failing `make check`, and so every close in the repository, with no remedy that was not itself the noise. The exemption is now derived from what the commit DID: its diff touches `CHANGELOG.md` and nothing else, and it adds a `## [x.y.z](…)` version heading, both of which git answers. A gate close stays a subject test, because a gate close IS a subject convention — `bl` writes those words. `delivery_id` therefore no longer reads the promotion at all, and returns the id for a "release prep:" subject like any other [bl-47b4]
- **`apply_patch` refuses an add section with no `+` lines.** An add whose body was empty parsed, wrote a 0-byte file and answered with the `applied` receipt — the one thing that stops a model retrying — and then took the name, so the very next add of that path refused as already-existing and the model read its own patch grammar as broken. Twice in one test lane a conversation ended with a 0-byte deliverable and a receipt saying it had been written. The section's whole payload *is* its `+` lines, so zero of them is a malformed section rather than a request for an empty file: it declines beside `update of <path> has no hunks`, in the same voice, and the message names the repair (write every line with a leading `+`, a blank content line being a lone `+`). A genuinely empty file is `bash`'s `: > path`, which says what it means. ARCH §3.3 and the tool's own input schema carry it. `parse.rs` passed the per-file cap under the addition and splits at `parse/section.rs`: the envelope walk owns what a patch *is*, a section body reads the lines between one header and the next, and the two were already separated by a function boundary [bl-c4a2]

## [0.0.10](https://github.com/mudbungie/litany/compare/litany-v0.0.9...litany-v0.0.10) - 2026-09-04

- **`compare` says whether the pass@1 delta is real, not only how big it is.** Each side printed its own Wilson interval and the difference between the two point estimates, which answers nothing about the difference — and the v1.0 criterion (ARCH §12) is a variant beating baseline "by a statistically significant margin on pass@1", a question two overlapping intervals settle in neither direction. The total block gains one named method beside its assumptions: an **exact two-sided sign test, paired per task** over the shared tasks' pass rates, with the better/worse/tied counts so a verdict resting on three moving tasks out of fifty says so. Paired because runs cluster within a task — they share its prompt, its fixture and its checker — so pooling 50 tasks × 5 runs as 250 independent Bernoulli trials would understate the standard error and manufacture significance out of the clustering; the task is the unit, and each contributes one paired observation because both arms saw it. Exact rather than approximate: the null is a binomial at p = 1/2 in closed form, so there is no normal approximation, no variance estimate and **no new dependency**, and the tail is summed from the pmf's own recurrence because `C(n, k)` overflows every integer type long before a suite's task count does. Ties are discarded rather than split — a task that did not move carries no evidence about direction — and a comparison where nothing moved reports *no verdict* instead of p = 1, the same rule the report already gives a missing metric. The method's price is printed with it: it reads each task's direction and never its size, so it is conservative about a variant that moves a few tasks enormously, and the per-task block above it is where the sizes are. Never a model judging, and no new instrumentation — every input was already in the saved records [bl-a35e]
- **an evaluation's arms run interleaved, not one after the other.** bl-f838 holds every declared control equal by construction, but time is an undeclared one: variants executed to completion in sequence, so on a live evaluation long enough to matter, every provider-side change mid-run landed entirely on the later arms and read as a difference between workflows. The execution order inverts — (task, run) outside, the experiments inside — so the arms of one cell run adjacent in time. Round-robin rather than a seeded shuffle, on purpose: adjacency is stronger than evenness, since a shuffle spreads drift evenly across arms while pairing puts the two measurements of one (task, run) within seconds of each other, which is the design the paired comparison (bl-a35e) reads — and it needs no seed to reproduce. Nothing else moves: run directories are still `base/<experiment>/<task>/<run>`, failing-run archives are still namespaced by variant, and the record's arms, tasks and runs come back in the same order, so this changes WHEN each run happens and never what is recorded. `runner::evaluate` is deleted rather than left beside it: a second entry point is a second execution order, and one experiment is `evaluate_all`'s general path with a single arm. ARCH §9.3 carries it [bl-b653]
- **the descriptor cut follows the config tip, instead of pinning at the fork.** `descriptions/**` is cut to a role's `tools:` grant at the dispatch commit and was never re-cut, which was the whole story while fork was the freeze. Under follow-the-tip the grant moves at every step boundary and the tree did not: a tip that WIDENED a grant left the agent calling a tool nothing in its tree described, and one that REVOKED a grant left a convincing on-disk schema for a tool its wire array no longer declared — the exact failure the cut was built to close (yog bl-55b1), one config edit later. The refresh is the cut re-run, not a second mechanism: the same two halves the fork calls, with **git** answering whether anything moved (`status --porcelain -- descriptions`), so nothing records which commit the tree was last cut from and the unchanged boundary is the general path rather than a case. It commits what moved and commits it BEFORE the read-state capture, because the wire reads descriptors off the worktree while replay re-assembles against `meta.json`'s `commit` — the same shape and moment as the boundary's other landing acts, the inbox drain and the child-result interpretation. Three rulings ride with it. **It re-cuts but does not re-decline**: the fork's refusal of a grant the commit does not describe lands before a branch exists, and killing a running conversation over an operator's config edit is the very failure class follow-the-tip was ruled in to fix — so the undescribed tool is simply absent from the tree, `tools::compose`'s intersection drops it as it drops any absent schema, and an operator notice names the commit, the role and the tool. **Undescribed is not revoked**: the drop half reads the grant whole, so a still-granted tool the commit stopped describing keeps its bytes (a config disagreement must not destroy the only surviving description) while a tool the tip removed from `tools:` loses its stale copy. **Step 1 does not refresh**, its boundary being the fork the caller already resolved against — the carve-out the per-step resolution already had. One neighbour moved: a reviewer's proposal now excludes `descriptions/**` from what it reads as the reviewer's edits, beside `messages/**` and `summary/**`, all three being harness-written on the branch — without it a tip moving mid-review refused the whole proposal as *Outside*, precisely when a review is most worth having. The two drivers' shared model-call middle — snapshot the request, call the adapter, classify a stop, record `meta.json` — comes out into `dispatch::one_call` on the way past, the one stretch of a step with no per-driver decision in it and the pair whose only divergence was `break` against `return`. ARCH §2.2/§3.3 and `docs/DESIGN_CONFIG_FOLLOW.md` §4/§5 carry it [bl-37cd]
- **`litany workflow`, bare, answers which workflow governs an agent.** The workflow mark is standing per-agent state (bl-f928) that no read surface reported: an operator could set it and could clear it, but could only ASK by running raw git against a ref namespace no verb printed — and the answer they needed was never in the ref alone, because the nearest mark on the agent's *descent* wins, so a child's workflow can be an ancestor's mark. The read is one line on stdout: the commit whose `workflow.yaml` governs, the `config/*` lineage standing on that commit when one does, and where the answer came from — a mark on this agent, a mark on a named ancestor, or the followed lineage (with the diverged-lineage count when control is held at the fork commit). The read and the resolver compose the same `workflow_source::source_of`, so the surface cannot drift from what resolves at a step boundary, and `nearest_mark` now answers with its holder beside the commit because the holder is the half the read exists to show. Three subtractions rather than additions: **not** a row in `litany scan`, where the ball filed it — `scan` is an act that sweeps and launches drivers, and asking a policy question must not fork anything; **not** a new verb, since the fact already has an owner; and **bare no longer marks** — it used to mean `--config default`, so the gesture that reads most like an inspection silently pinned an agent, and a write now names its target. That is `litany proposal`'s shape, which ARCH already calls "the `litany workflow` shape". ARCH §3.4/§6, TAXONOMY, README and `docs/DESIGN_WORKFLOW_SWITCH.md` §2/§5 carry it [bl-5c02]
- **every step record names the config commit it resolved from.** Under follow-the-tip (bl-403b) "which config governed step N" stopped being derivable from the branch's ancestry and became a fact about *when* the step ran — knowable only if the step writes it down, and nothing did: `request.json` captures the policy's byte-for-byte EFFECTS (model id, soul, tools, retry) but never the commit identity behind them. `meta.json` grows two fields beside its existing `commit`: `config_commit`, the followed commit all control was read from, and `workflow_commit`, the commit whose `workflow.yaml` the step ran — the nearest standing workflow mark's when one stood (bl-f928), else the same sha. **Both are always written, neither conditionally**, so a reader that finds them equal knows no mark stood rather than having to tell "no mark" from "not recorded"; their disagreement IS the record that a mark stood. Neither is re-derived on read: a mark is a ref an operator can rewrite between the resolution and the question, so `resolve_workflow` now hands back the commit it read the workflow from beside the workflow itself and `WorkerConfig`/`Resolved` carry it down to both step-loop drivers — one home, the resolution that actually happened. Diagnostic provenance in the §2.3 sense, never a control input, and `commit` remains the one field replay is premised on. Grows-only serde: a `meta.json` written before the fields reads back with both `None`, which keeps `budget::derive`'s wall-clock sum from scoring every historical step as zero. ARCH §2.3 and `docs/DESIGN_CONFIG_FOLLOW.md` §1/§5 carry it [bl-e4a0]
- **`mark_for_deletion` judges what a nomination would REMOVE, not the string it names.** The not-compaction-eligible predicate matched the nominated path exactly, while the tool stages `git rm -r` — so every not-eligible class had a walk-around one directory up: `messages` sheds the dispatch entry, `.` sheds the system slot's `goal.md`/`soul.md`/`name` and the lineage's `facts.md` and with them the whole worktree, `summary` sheds the pass's own product. One shape closes all three rather than an ancestor rule beside an exact one: the two path-derived classes are now read against the nomination AND against every index entry `git ls-files -z -- <path>` says it would take — the same list `git rm` acts on, so the two cannot disagree — and the decline names the member it hit rather than the directory, so the model is told which file it may not shed. The third class needed no change: the pathspec its own-product diff already hands git resolves over a directory's subtree, which is measured rather than assumed. Shedding `messages` wholesale is refused and that is the answer, not a cost — the dispatch entry's reason, the operator's only copy of the opening prompt, does not weaken because the gesture was coarser, and the siblings stay nominable one at a time; a directory holding nothing not-eligible is still shed whole, which is what keeps the summary chain bounded. Unobserved in the wild, closed on the same knowable-from-the-path argument that closed the classes it defeats. ARCH §2.7 carries the amendment; `compactor/tools/tests_removal_set.rs` pins both directions [bl-7234]
- **a `grep -q` fed by a pipe answers FALSE when it matched.** `grep -q` exits the instant it matches and closes the read end; the writer is then killed by SIGPIPE part-way through its own write, and `set -o pipefail` takes the pipeline's status from that dead writer rather than from the reader that answered — so the pipeline reports failure exactly when the pattern MATCHED (`PIPESTATUS` reads `141 0`). It is a flake while the subject fits one pipe write and a certainty when the writer outruns the buffer. Six sites: five in `scripts/leak-scan.sh` — `scan_paths`, where the shape is `&& report` and a false answer DROPS a real forbidden-path finding in silence, `scan_binary`, and three in the self-test's `fixture_lines`, where it calls a live rule dead at random — and one in `scripts/smoke.sh`, whose transcript-ref check failed the live run precisely when the transcript commit was there. Each reads a herestring now, which has no second process to die. The guard is structural and lives at the foot of `--self-test`: every tracked bash script under `scripts/` and `.githooks/` must be free of the shape, a foreign `#!` skipped, a file with no `#!` in scope as a sourced fragment, the pattern written so it cannot flag itself, and enumerating zero scripts failing outright. `fixture_lines` also asks whether the fixture reads as text before judging the rule, so an unreadable file and a dead rule stop arriving as the same sentence. The scanner passed the 300-line cap under the additions and splits on the seam thrall and yog already use: `scripts/leak-selftest.sh` holds the harness, sourced into the scanner's own shell so it keeps proving the shipped mechanism rather than a copy of it. Reasoned and measured on yog bl-e33a [bl-d3bc]
- **the 0.0.9 section names every delivery its tag carries.** The `0.0.9` heading was stamped one delivery early, so the tagged tree shipped a section that did not name `bl-d21b` — the brazen `=0.0.14` pin the tag actually carries. The bullet moves under the heading it belongs to, which is the whole of the change: `make promote-changelog` stamps what is written at the moment it runs, and what was written was one bullet short [bl-7468]
- **the auto-merge job waits for GitHub to finish computing mergeability.** Mergeability is computed lazily, on demand, and reads `UNKNOWN` while GitHub works — so the single read taken moments after release-plz refreshes the release branch can be `UNKNOWN` for reasons that have nothing to do with the pull request. The 0.0.9 release-prep landing, the one push whose whole purpose was to release, held on exactly that and merged nothing; an unrelated lane's push ten minutes later re-judged and merged. The reconciler recovering is the design, but it must not be the FIRST answer when the push being judged is itself the release act, so the open set is now re-read a bounded five times, ten seconds apart, while any pull request in it says `UNKNOWN`. The `gh pr list` read is folded into bl-0187's rule at the same time — it was the one read still under bare `set -e`, and a transient failure there now holds instead of reddening the release run [bl-d90b]

## [0.0.9](https://github.com/mudbungie/litany/compare/litany-v0.0.7...litany-v0.0.9) - 2026-09-04

- **the brazen pin moves on to `=0.0.14`, and the window trigger's survey is re-read against what it brought.** 0.0.13 is brazen bl-c655 and it is the change bl-4c64 named as the one that would reverse its verdict: the `context_window` on the `Usage` event stops being "the resolved row's cached `Model.context_window`" and becomes the answer to *what does this turn divide by?*, read most-specific-first from three sources — what THIS request's body pins (`ollama_chat`'s `options.num_ctx`, which truncates capacity to what the server will allocate), else what the provider's list SERVED, else what the `[[provider]]` row DECLARES in a `context_windows = { "<wire-model-id>" = <limit> }` table. 0.0.14 is brazen's own packaging (an `include` allowlist), which changes nothing litany links. **Nothing in litany moves and the shipped default does not flip**: the key means the same thing whichever rung answered, so `checkpoint/usage.rs` reads it unchanged, and both new rungs are AUTHORED configuration — brazen ships no row declaring one ("brazen declares no capacity it did not observe"), so all eight built-in rows still state no window on a fresh box and a `window_percent` template would still decline at the first boundary after the first model entry. What changes is the BASIS: bl-4c64 refused because brazen could not state a window for seven of eight rows, and the refusal now stands because a stated window is authored and a shipped default may not assume an operator authored it — leaving one path that would flip it, a provider's own list serving the number. Two sentences bl-3fe6 wrote are struck as false since 0.0.13 ("until brazen states it, that operator's row is still declined" and "what would move it is unchanged: a change in brazen's rows"): a pinned `options.num_ctx` IS a stated window now. Recorded in ARCH's bl-d21b shipped-state note and `docs/DESIGN_CONTEXT_ECONOMY.md` §5.1/§5.2; the README's install commands and version rendering move with the pin, whose one home is `Cargo.toml`. No code moved [bl-d21b]
- **the auto-merge job holds on a fact it cannot read instead of going red.** Its first armed run (gated sha 5907444c) printed `open pull requests: 1`, met `gh: HTTP 504` on guard 5's head-commit read, and died under `set -e` before printing a single verdict — a transient API error reddening a release-plz run, where red should mean the tree or the release is broken. All three API reads (the head commit's parent, the head's `Cargo.toml`, the gated tree's `CHANGELOG.md`) now take the `if ! x="$(...)"` form and print a hold naming what could not be read, because the job is a reconciler and every push to `main` re-judges the whole open set within minutes. The two ACTS stay loud: `gh pr merge` and the post-merge dispatch are not reads [bl-0187]
- **the inbox substrate splits on the axis its tests already had.** `src/prompt/inbox/mod.rs` sat at 299 lines, one under the wall, which is the state that fires on whoever touches the file next at the moment they are finishing something else. Two files come out of it and no behaviour moves: `launch.rs` takes the `Launcher` seam, `AdvanceLauncher`'s detached spawn with its `driver.log` sink and `setsid` hook, `ProbeOutcome` and `probe_and_launch`; `cli.rs` takes `MessageError`, `cli_message`, `cli_run` and `resolve_cli_sender` — the wiring, with no inbox fact of its own. `mod.rs` keeps what the inbox *is* (`INBOX_DIR`, `USER_SENDER`, `inbox_dir`, `parent_of`) and re-exports the names prod callers already used, so `inbox::probe_and_launch` and `inbox::cli_run` read as they always did; the three names only tests reach now come from `inbox::cli` outright rather than through a re-export nothing in the library used. The axes are the ones `tests/launcher.rs` and `tests/probe.rs` were already split on, which is the evidence the seam is real. ARCH §2.11's two shipped-state notes name both new files [bl-6a7c]
- **`DESIGN_CONTEXT_ECONOMY` §6 states the invariant instead of naming a hole.** The section said the engine "appends nothing" for a tool routed to a foot and that "that foot may carry its own discovery". Checked against the code, the first is not a state litany can reach and the second is a door onto nothing: `workspace::cwd::effective` takes the `cd` mark **only when the path `is_dir()` in the engine's own process** and otherwise answers the agent's worktree, so an agent's effective cwd is by construction a directory the engine can stat and read, and §6's `std::fs::read` discovery is total rather than best-effort. The routed worktree lane carries that same engine-side path to a `subject_cwd`-consenting entry, which yog `REMOTE` §5.4 places on the co-located foot because that box holds the worktrees; in every other lane the foot runs at the operator's own entry cwd, a different tree's instructions — and since "shown" is derived per framed path and nothing unmarks it, a foot-side discovery would tell the agent once and permanently about a directory it cannot `cd` into. A routed capture therefore stays three facts. The clause is replaced by the invariant, the reasoning, and the one condition that reopens it: an agent worktree that is not on the engine's box, which nothing litany ships produces. Doc only; the thrall ball that found it (thrall bl-4b32) closes refused on this amendment [bl-d1b1]
- **the release PR merges itself.** `release-plz.yml` gains a `merge-release-pr` job (`needs: ci, release-plz-pr, release-plz-release`) that judges every open pull request on every push to `main` and merges the release PR, then dispatches the workflow so the merged bump publishes — the merge was `GITHUB_TOKEN`'s and therefore triggered nothing, and this repository has no secrets at all (`actions/secrets` answers `total_count: 0`), so neither yog's PAT-and-`workflow_run` mechanism nor lernie's release-workflow-completion one transplants; the gate is this run's own `ci` job, reached by `needs:`, because a `workflow_run` arm would break trusted publishing. What gates the publish here was established before anything was designed: the release PR's own checks gate nothing — every `pull_request` CI run on a `release-plz-*` head in this repository has started ZERO jobs (30 of them, `action_required` or a jobless `failure`) while the releases published anyway — so a merge gated on them or on the check rollup would merge nothing, forever. Six guards stand instead, five of them thrall's (branch shape, author, `Cargo.toml`/`Cargo.lock` only, not-draft-and-`MERGEABLE`, and the head's first parent being the commit `ci` just passed), and the sixth this repository's alone: `CHANGELOG.md` at the gated commit must already carry the `## [<version>]` heading `make promote-changelog` writes. Without it a version would ship per push whose own tagged tree does not name it — 0.0.8 shipped exactly that way — so the hand the ruling removes is the click on the pull request, and the act that remains is the one that writes the release's notes [bl-6364]
- **the brazen pin moves on to `=0.0.12`, one release after the last bump reached the gate.** 0.0.11 is repository infrastructure on brazen's side (an auto-merge job for its own release PR) and changes nothing litany links. 0.0.12 publishes a per-row **shape capability** on the read surface: `Protocol::shapes()` answers `tools` and `multi_turn` per dialect, `bz --list-providers` gains a `shapes` column reading `tools,multi_turn` on every HTTP row and `-` on `claude_code`, and the declaration is proved against each dialect's own `encode` rather than asserted — so a host choosing a row for a tool-bearing role can refuse it at SELECTION time instead of discovering the refusal at encode on its first call. litany reads neither column today; the pin moves because the linked types and the `bz` the load-time guard demands are one version, and a pin that lags is a `bz` an operator cannot install from the README [bl-a825]
- **the deposit sender is injected at the binding, not read out of the process environment.** `inbox::cli_run` resolved `litany message`'s sender with a `std::env::var_os` of `LITANY_CONV_BRANCH` — a per-PROCESS fact reached from inside a verb, which is the one thing `cmd::Fx` exists to prevent (ARCH §3.4: every process-global is a field the binding supplies). Under the test binary, which runs its beats in threads of one process, a sibling beat setting the §3.3 contract vars for its own run decided which sender an unrelated in-process `message` recorded: the deposit landed in the right inbox under the wrong name, so `cmd::tests::naming::a_dispatched_child_wears_its_name_and_message_resolves_it` counted zero `user-` files and failed — reproduced 1 in 15 full-module runs at 24 threads, and 0 in 30 after the fix, including 30 run beside a concurrent whole-suite build. `Fx` gains `conv_branch`, `cli_run` takes it, and the exec binding reads the variable once at the process edge; `cmd::seam` re-exports `ENV_CONV_BRANCH` so the name still has one home. The probe beat that could only assert "a single file landed", because it could not name what the file would be called, now pins both readings by name, and the inbox tests gain `launcher.rs` — the beats that fork a real detached driver split from the ones that decide whether to launch at all, which is the axis the tests module was already split along [bl-b5b1]
- **pin brazen `=0.0.10`, and read the prompt side off the counter brazen now serves.** brazen bl-d192 seals `input_total_tokens` on every `Usage` event — the call's whole prompt with the cached slices included, resolved once per protocol shape by the decoder that knows which dialect answered, all five of them stamping it — with the documented consumer rule `input_total_tokens / context_window` is fullness. litany had two homes deriving that number instead: the `window_percent` trigger summed `input_tokens + cache_read_tokens + cache_write_tokens` (double-billing the cached slice on the three dialects whose prompt counter contains it), and budget spend folded `max(input, cache_read + cache_write) + output` as a deliberate floor, its own doc naming brazen bl-d192 as the day it would collapse. Both now take the served counter, and both keep the old reading as a **fallback keyed on the record's age, not the protocol's shape** — a `messages/NNN-….json` or a `response.json` line written by a pre-0.0.10 `bz` carries no total, and absent stays absent rather than becoming a fabricated `0`. brazen bl-f19d rides along in the same pin: a provider row's `body_defaults` `extra` folds one namespace deep, so an `ollama` row's `options.num_ctx` reaches the request and the window a model runs with can be the same declared fact this trigger divides by. ARCH §2.3/§6 and the bl-a537 shipped-state note, `docs/DESIGN_CONTEXT_ECONOMY.md` §5.1; the README's install commands and version rendering move with the pin, which has one home in `Cargo.toml` [bl-3fe6]
- **the compaction default stays commit-counted, and the survey that decided it is recorded.** bl-a537 shipped the `window_percent` trigger and deferred the flip of `template/workflow.yaml` to it "against a surveyed set of rows"; this is that survey, over the pinned brazen 0.0.9, and it refuses the flip. brazen lifts a model's context window out of the provider's own models list under a key the protocol or the row names, and caches it per row — so a row states a window only if a key is named AND the list has been discovered. Of the eight built-in rows exactly one names a key (`google`, `inputTokenLimit`); `anthropic_messages`, `openai_chat`, `openai_responses` and `ollama_chat` all default to the empty key and `claude_code` has no models shape at all. And the data plane's own cache writer stores a bare id with no metadata, so even `google` states nothing until `bz --list-models` has run for it. Since an unknown window is a loud decline at the boundary rather than a quiet "not due", a flipped default would let such a workspace take one step and no more — so `every_n_commits: 20` stays, `keep_recent_tokens` stays unset beside it, and the variant stays a two-line opt-in. Recorded in ARCH's bl-4c64 shipped-state note and `docs/DESIGN_CONTEXT_ECONOMY.md` §5.1/§5.2; what would reverse it is a change in brazen's rows, not in litany. No code moved [bl-4c64]
- **the hermes-harness adoption wave, delivered as one landing.** The umbrella carried the eleven changes bulleted below it — the facts/procedures/history separation and its durable-facts document, the frozen bounded head with progressive disclosure, post-response learning through staged proposals, programmatic tool composition, durable delivery and recoverability — onto its own ref, child by child, and landed them together so the wave is one commit and one review rather than eleven interleaved ones. It ships no behaviour of its own: every line of product is a child's, and this bullet exists because the delivery did [bl-8175]
- **`litany proposal <workspace> [<id>] [--accept | --reject]`: the operator settles what a reviewer staged.** One verb, modes by argument: bare it lists every `proposal/*` — id, lineage, parent, fresh or stale, diffstat, subject — an id shows that proposal's message and whole diff, `--accept` fast-forwards its lineage onto it and `--reject` deletes the branch. **Fresh and stale are derived when asked**, from the proposal's parent and the head of the lineage standing on it, and stored nowhere; acceptance hands git that same parent as the expected old value of an `update-ref`, so the test the listing rendered is the test git performs, atomically, and the branch is deleted only after it lands. A stale proposal is refused naming the tip it now stands behind — its reviewer read a config that no longer governs, so there is nothing to merge forward — and a parent two lineages stand on is refused naming them rather than choosing one. Follow-the-tip carries an accepted commit to every agent on the lineage at its next step with no act per agent, proved end to end on the stub-adapter harness: a scripted reviewer patches a workspace skill and answers, its dispatcher stages the proposal **without a model call**, an accept moves the lineage, and the dispatching branch's next election reads the patched body. `--accept`/`--reject` require an id (a verb that acted on "the only one" would do something else the day a second was staged), `litany delete` reaps `proposal/<agent-id>` beside the agent's branch and its marks, and `src/cmd/mod.rs` made room for the verb by moving the binding seam — `Fx`, `Outcome`, `Error` — into `cmd::seam`, re-exported at `cmd::*`, with the parity checker naming `cmd`'s two non-verb modules as a pair (ARCH §3.4 amended: the surface splits along that one seam and no other) [bl-9a65]
- **`stage_proposal`: a reviewer's edits land as one commit on `proposal/<reviewer-id>`, and reach no lineage.** The reviewer's return is consumed by a landing shaped after the compaction landing and sharing its epitaph gate (only a `final-response` return stages; any other delivers as the ordinary obituary): the diff is the reviewer's own commits — its dispatch commit's tree against its terminal ref's, never `merge-base` with the dispatcher, whose history the compactor forked beside it rewrites underneath — minus the branch's transcript, which every executor writes and no reviewer authored. What is left must fall inside two path classes, a workspace skill body under a name the install pool does not hold and the durable-facts document, or the whole proposal is refused naming the path. Freshness is commit identity: the reviewer's dispatch commit records the followed config commit it read at `refs/litany/config-read/<agent-id>` (a per-agent mark like `retarget`, reaped with the agent), and a lineage that advanced since is refused as stale rather than three-way merged. An empty proposal writes nothing — no branch, no ref, no notice, the expected common outcome. The commit is minted through the routine `litany config` is, which gained one parameter (the branch a pass lands on), so the pool-name collision, the `SKILL.md` parse and the facts cap are a proposal's refusals too, in one home, at proposal time rather than at acceptance. `Deps` gained the data root, the pools being what a proposed skill name is judged against. `docs/DESIGN_LEARNING_LOOP.md` §3/§4 amended on implementation (the transcript is excluded, not refused; one pool query decides the skills class; the read mark; the cap's single home), ARCH §2.3 gains the `proposal/*` namespace and §6 the shipped executor [bl-5b62]
- **`multi_tool` retires into the program.** The envelope's whole job — one model round trip, N tool executions — is what a `python` program does with its list written as it runs, so keeping both was two paths to one saving. Deleted: the built-in and its fan-out (`tool_step/multi*`), its schema, its skill, and its entry in the shipped `worker` grant; the tool window now answers **no** tool name itself, and every invocation it clears goes to the executor. Deleted with it, having lost its only caller: the executor's batch API (`ToolExecutor::execute_all` and the `spawn_fan` / `route_fan` backends) — a fan is a program's own thread pool over its stub module now, and the harness still classifies no tool as safe to overlap. What survives is folded into the program's paragraphs in ARCH §3.3: no bypass (each inner invocation re-enters the grant gate and the control), one commit for the whole invocation, and one `tool_result` per `tool_use` id. **The history rule is intact and pinned both ways**: a transcript that already names `multi_tool` still assembles — the request declares it with the stand-in `{"type": "object"}` schema every undescribed name gets, because the array is closed over the history it ships — while a *fresh* `multi_tool` invocation is declined in band as the ungranted name it now is. `docs/TAXONOMY.md`'s *multi-tool envelope* entry retires as an obituary; *inner invocation* stays, widened to any invocation a tool raised [bl-99bb]
- **the `python` built-in: one round trip that runs a program which composes the agent's own tools.** Input is `{program}` — python3 source the model authored — fed to `python3 -` in the agent's current working directory with no time limit. Before it runs, the built-in generates `litany_tools` from the calling role's **effective toolset as the grant gate reads it at that step** (the `tools:` grant plus everything injected): one keyword-only function per tool, parameters from that tool's committed schema, docstring from its description, each one a `subprocess.run` of `litany invoke` — so a program reaches the window through the front door and nothing else, and the module cannot offer a function the door would refuse. A call returns `Result(stdout, stderr, exit_code, ok)` and raises only when the door itself cannot be reached, so a tool that ran and failed is a value the program branches on; a name python cannot spell is reached through the module's general `invoke(name, arguments)`. Each inner call lands its own record under `steps/<agent>/<NNN>/tools/<tool-id>-<k>/`, beside the module the program imported it from — diagnostic, out of the worktree. **Only the program's stdout enters context**: no inner result is projected into the transcript, not a line and not a tally, which is the saving the tool exists for. No per-invocation deadline (`litany stop` and the whole-tree budget are the bounds `bash` has) and no probe for the interpreter (`python` assumes `python3` as `bash` assumes `sh`; a missing one is the in-band exit 127 a missing binary is). The door verb's caller resolution is now shared with it (`dispatch/door/caller.rs`) and the spawned-child SIGTERM cascade is shared with `bash` (`builtin/child.rs`). `bash`'s definition gains the `timeout(1)` sentence it was missing. ARCH §3.3, `docs/DESIGN_CODE_EXECUTION.md` §2.2/§2.7 [bl-0009]
- **`litany skills <workspace>`: the curator is a query.** One row per skill both homes offer — name, owner (`pool` / `workspace`), state (`active` / `unused` / `archived`), last use and last patch — oldest-used first, with no counter, no store, no curator process and no `stale` horizon. Every field is derived from git: **last use** is the newest commit on an `agents/*` branch that *added* `skills/<name>/` (the `load_skill` copy is the use), walked `--not --branches=config/*` so the config commit that authored a workspace skill is not read as an election by every agent descended from it, and `--branches=agents/*` so a deleted agent's elections leave with its ref; **last patch** is the newest `config/*` commit touching either `skills/<name>/` or `skills/archived/<name>/`, so the archival move is itself a patch and a pool skill — the install's, patched by no lineage — reads `-`. A tool-claimed skill is `active` with no election at all, because it composes as that tool's `description` on every model call. Ages are git's own `%cr`; where to draw the line is the reader's. `--config <name>` names the lineage whose tip holds the workspace skills, defaulting to `default` like every other config-naming verb — one amendment to the design as filed, because a workspace may carry several lineages and "the followed config commit" is not a fact a workspace-scoped verb can derive. A workspace with no skills prints the headers and nothing else. ARCH §3.3/§3.4 and `docs/DESIGN_LEARNING_LOOP.md` §5/§9 amended [bl-ae06]

- **the retained tail can be stated in provider-reported prompt tokens: `compaction.intermediate.keep_recent_tokens`.** `keep_recent: k` keeps the last k commits, which is a proxy — commits differ by orders of magnitude in what they cost to re-send. The token form states the thing itself: keep the longest stretch of the transcript that cost at most n prompt tokens to append. It needs no new state and no tokenizer, because every model entry already records what the branch's prompt side stood at when it landed (ARCH §2.3), so the cost of a stretch is the difference of two numbers the provider stated. The compaction point is derived by walking the branch's model entries newest-first, bounded below by the same checkpoint origin the clock reads, and taking the last one the budget still reaches — always a step boundary, since a prompt count exists only where an entry landed. A branch whose whole uncompacted stretch already fits has nothing to compact and the flush skips, exactly as an under-`keep_recent` span does. Declaring both tails is refused at load: one fact in two units, no invented precedence. The shipped `basic-agentic-loop` sets neither — a token tail under a commit clock re-walks the transcript at every boundary while the span keeps returning empty, so it belongs with the `window_percent` trigger and moves when that does. ARCH §2.6/§2.7/§6, `docs/DESIGN_CONTEXT_ECONOMY.md` §5.2 (amended: the point is the *oldest* commit inside the budget, not the newest); `schemas/workflow.json` regenerated [bl-bc20]
- **context files ride the tool result.** Every result a tool call produces now carries, appended after its envelope, each `AGENTS.md` / `CLAUDE.md` on the path of the agent's working directory that its transcript does not already show it — the names are the governing workflow's new `context_files:` list (ARCH §3.3, §6; `template/workflow.yaml` ships `[AGENTS.md, CLAUDE.md]`, and omitting the block discovers nothing). The path is the enclosing repository's top level down to the cwd, top first, else the cwd alone when it is inside no repository; each file is framed `<file path="…">` like every other file the model is shown (§5.3) and bounded by `tool_output:` **as its own stream**, so a long `AGENTS.md` cannot eat the allowance the tool's own output needs. It hangs on the cwd fact rather than on `cd`: the fact has two writers and the `--cwd` seed has no result of its own, so a seeded agent's *first* tool result carries its directory's files. "Already shown" is a query over the committed transcript for a tool entry framing that path — no mark is written, so a compaction that removes the entry shows the file again, which is right, because the model lost it. The pinned head never moves: the append is a transcript-tail append, the one cache-safe direction (§5.5). A settlement (§2.9, §6) renders no envelope and appends nothing; the files stay due for the next real result. The mark-or-worktree cwd rule gains one home, `workspace::cwd::effective`, now that the executor and the tool window both ask it [bl-b66b]
- **the compaction landing writes a second product no model authors: the extract, `summary/<NNN>.refs.md`.** Code derives it at the landing from what the compaction removes from context — the `messages/` entries the pass nominated for deletion, read out of the compaction point — and stages it into the base beside the compactor's own `summary/<NNN>.md`. Five sections in one fill order under one byte cap: verbatim user messages (the `NNN-user.md` bodies), error strings (the last line of each `is_error` tool result — a non-zero exit is exactly what makes one, so the review's two classes are one read once), pull-request numbers, commit shas and paths; each deduplicated, newest first. It **widens no toolset** — the compactor still holds `write_summary`/`mark_for_deletion`, deletion-only stays structural, and this is a pure function of git, replayable, correct by construction where prose is correct by judgement. The name sorts after its summary (`003.md` < `003.refs.md`), so the model reads the prose first and `drop_oldest_summaries` sheds the pair together, and `003.refs` does not parse as an integer so the summary numbering is untouched. `compaction.intermediate.extract_bytes` is the cap and the whole switch — omit it and no extract is written, severable like `tool_output:`; the shipped basic agentic loop and `learning-loop.yaml` carry `32768`. Three ways it writes nothing are one rule, the general path with empty inputs: no cap, no summary for it to sit beside, no reference in what was removed — and an extract in which not one reference fits is no extract, not a truncated one. Its not-eligibility is structural rather than a fourth predicate: the landing stages it into the *dispatching* branch, so a pass can never nominate its own, while an earlier pass's stays nominable exactly as its summary is. ARCH §2.7/§6, `docs/DESIGN_CONTEXT_ECONOMY.md` §5.3, `docs/TAXONOMY.md` §3; `schemas/workflow.json` regenerated [bl-e655]
- **`search_history`: the model can read the workspace's own history back, verbatim.** A new built-in whose subject is the conversation (`cd` and `load_skill` are the precedent, so it works even where `bash` is routed to a foot on another machine). `{"pattern": "<text>"}` runs a fixed-string pickaxe over every `agents/*` ref of the workspace — every agent's transcript, not just the caller's — and answers with each hit's `<commit>:<path>` address, one per line, then the newest five entries' bytes framed by their address and cut to 4096 head + 4096 tail with the §3.3 marker naming the address to follow; `{"entry": "<commit>:<path>"}` returns that one entry whole and byte-for-byte. Exactly one input: neither, both, or a third knob is a decline, because a `limit` or a `scope` is a question the address already answers. No second store and no index — git is the search surface, and the compactor's ref is what keeps a squashed span reachable (pinned by a test that lands a real compaction and then finds the pre-compaction entry through the archive). One correction to the design as filed: the rebase-forward landing *replays* the live tail rather than sharing it, so an entry can be added by two commits; identity is `(path, blob)` and the newest address wins, or every compaction would double the listing. `GitRunner` gains `run_capture_bytes` — a trimmed, lossily re-encoded blob is not the entry that was committed. ARCH §3.3 and `docs/DESIGN_CONTEXT_ECONOMY.md` §4 amended [bl-aafa]
- **a fourth compaction trigger: `window_percent`, due when the branch's last usage fills n percent of the model's context window.** `compaction.intermediate.trigger: window_percent` takes `n` as a percentage in `1..=100` (refused at config load outside it) and reads both of its numbers off the read-state tree, provider-reported: the prompt side of the newest `messages/NNN-<model-id>.json`'s `usage` sibling — `input_tokens + cache_read_tokens + cache_write_tokens`, each absent counter contributing nothing — against the `context_window` the same report carries. litany computes neither and keeps no per-model table: the window arrives in band on brazen's `Usage` event — **the pin moves `=0.0.8` → `=0.0.9` to reach it** — and the transcript writer folds it in with no edit, because the fold serializes the whole `Usage` rather than named fields. A last usage carrying **no** window is a loud decline naming the model, never a `false` — the one answer that would leave a configured trigger silently dead; a branch with no model entry yet is simply not due. The shipped `basic-agentic-loop` still declares `every_n_commits: 20`: the variant is available, not defaulted, because a provider row stating no window is declined and defaulting would refuse those workspaces at their first boundary. ARCH §2.7/§6, `docs/DESIGN_CONTEXT_ECONOMY.md` §5.1; `schemas/workflow.json` regenerated [bl-a537]
- **`litany invoke` — the front door for one inner invocation.** A `tool_use` block `{id, name, input}` on stdin runs through the tool window's own gates in their own order — the depth refusal, the role's grant, the tool control — and then the executor; the invocation's **raw** result envelope goes to stdout and the process exits with the tool's own exit code, read back off the envelope's stated first line so the verb's two products cannot disagree. It commits nothing and enters no transcript: an inner invocation's worktree side effects ride the enclosing tool call's one commit, and what the model reads is the composing tool's output. The calling agent and the step to record under are derived, not passed — `LITANY_CONV_REPO` / `LITANY_CONV_BRANCH` as every built-in reads them, and the agent's in-flight step as the highest-numbered `steps/<agent-id>/<NNN>/`. Its body is the multi-tool's inner path lifted to a shared door (`src/prompt/dispatch/door.rs`), so there is one adjudication and not two: the depth refusal now covers any tool that composes invocations of its own, and a `hold`, which cannot park an invocation another tool is composing, degrades on both surfaces to the same in-band re-issue-top-level decline. ARCH §3.3/§3.4 [bl-bae9]
- **the tool stdio contract gains a third env var, `LITANY_TOOL_ID` — the `tool_use.id` of the invocation being executed.** ARCH §3.3's environment bullet handed a tool the calling agent's identity (`LITANY_CONV_REPO` / `LITANY_CONV_BRANCH`) but never the invocation's, so a tool could not name the `steps/<agent-id>/<NNN>/tools/<tool-id>/` directory its own record lands in — the fact a tool that writes beside its record needs (`docs/DESIGN_CODE_EXECUTION.md` §2.3). The executor now sets it on every spawn from the same `ToolCall` it records under, so the id in the environment and the directory name on disk cannot disagree, and a derived inner id (`<outer-id>-<k>`, the multi-tool's) rides through unchanged. A routing host is handed the same id on `RoutedCall` already and owes it on any spawn it makes, as it already owes `cwd`. ARCH §3.3/§3.6 amended [bl-e8d7]
- **the `reviewer` role ships inert, with the learning loop seeded beside the default.** The post-response learning loop's first landing is vocabulary and declarations, and no behaviour: `template/souls/reviewer.md` carries hermes's four look-fors (user corrections, reusable debugging or operational techniques, a loaded skill that failed or is outdated, a workflow worth packaging) and its two warnings (do not bias toward finding something to save — an empty proposal is the expected common outcome; never record an unresolved failure as a proven workflow), pinned as literal phrases by an install test; a `providers.yaml` row grants it `[apply_patch, read_file]` on the compactor's model — the grant *is* the confinement, no `bash`, no `dispatch`, no `message` — and a `manifest.yaml` entry orders `summary/**`, `skills/**`. The role is **declared and unbound** (ARCH §4.3), so an install that never binds it pays nothing. `Event::ReviewerReturn` and `Action::StageProposal` join the closed sets: `stage_proposal` parses and the §6 interpreter **declines** it with `ActionUnsupported` until its landing ships, rather than accepting it and no-opping. `litany prime` seeds `<config-root>/workflows/learning-loop.yaml` beside `basic-agentic-loop.yaml`, seed-if-absent — the basic loop plus `worker_flush: dispatch(reviewer)` and `reviewer_return: stage_proposal` — so switching a workspace onto the loop is a config edit rather than an authoring act. It is a second asset rather than a derivation of `template/workflow.yaml` (composing it would drop the comments a copied pool entry exists to carry), and a test holds the two in step: every block but `events:` must be equal, and `events:` must differ by exactly those two bindings. **The basic agentic loop changes by zero bytes** [bl-30fe]

- Design the post-response learning loop: a `reviewer` role dispatched beside the compactor at the compaction checkpoint, staging skill and durable-facts patches as `proposal/<reviewer-id>` config commits an operator accepts or rejects with `litany proposal`, workspace skills committed in the config lineage, and `litany skills` as a derived active/unused/archived query — `docs/DESIGN_LEARNING_LOOP.md`, ARCH §2.2/§3.3/§6 and TAXONOMY amendments; implementation filed per piece [bl-05e9]
- **a workspace's durable facts get a home: `facts.md` on the config lineage, cut into every fork's tree and pinned at the head.** `litany config` writes it beside `souls/`; the dispatch commit checks it out of the **followed config commit** into the new branch's tree (`git checkout <commit> -- facts.md` writes and stages, so no second `add`), and the shipped `worker` manifest pins it — so it composes as a path-framed head block, frozen for the branch's life, while an edit reaches every agent forked after it. The tree's copy is a function of the commit alone: a child whose dispatcher's tree carries a stale copy gets the followed commit's bytes, a lineage that dropped the file drops it from the tree, and a lineage that never authored one costs no git command at all. **The cap is 4096 bytes, refused at the write** — a constant of the artifact, not a manifest key — and it is checked at *both* writers of a config commit, `litany config` and `litany new` (whose seed can carry one from the config-root `template/facts.md` override, which is also how "facts every new workspace starts with" works, with no mechanism of its own). It must sit at the write because assembly never sheds a pinned path. Two doors refuse it besides: `mark_for_deletion` declines a nomination in-band — folded into the system slot's arm as one **dispatch-written head** class rather than a fourth case, since one reason covers both — and `--pin facts.md` is refused as harness-owned. One module owns the path, the cap, the cut and the refusal (`src/facts.rs`), the shape `src/skill.rs` has. The `compactor` does not pin it and the embedded template ships none. The reviewer's fresh read of the facts document (bl-e6ed) dissolves into this general cut: `reviewer_read` now checks out `skills/**` alone, since a role-keyed second checkout would be a redundant path to a tree state every fork already has. ARCH §5.5/§2.7, `docs/DESIGN_CONTEXT_ECONOMY.md` §3 and `docs/DESIGN_LEARNING_LOOP.md` §2 amended [bl-cb91]
- **the checkpoint forks the reviewer beside the compactor.** `worker_flush` runs **every dispatch it binds**, off the one compaction point the clock already chose, so the seeded learning loop's `[dispatch(compactor), dispatch(reviewer)]` is two children of one commit — the reviewer inspecting the very span the compactor is about to squash away — while the basic agentic loop's single binding still forks exactly one child, byte for byte. No second trigger, no second "since last" derivation, no new event. The role decides two things. Its **checkpoint goal**: `reviewer_goal` beside `compactor_goal`, short by design (which branch, what is in the tree, and the dispatching branch's own goal quoted verbatim — what a reviewer looks for is its soul's, and policy lives in config); a `worker_flush` dispatch of any other role is **declined** with `ActionUnsupported`, because a fork the harness has no goal to instruct is worse than a refusal. And its **dispatch commit**: the reviewer joins the compactor as ARCH §2.2's third principled keeper of the inherited dialog — the transcript is equally its subject — and the commit checks the followed config commit's `skills/**` and `facts.md` into its tree with the same `git checkout <commit> -- <paths>` the descriptor cut performs, *after* the lineage's bodies are dropped from the forked tree: what the fork point carried leaves, what the commit carries arrives, so a proposal is always a patch against the commit it will be parented on and a fresh read precedes every write by construction. Both classes are absent-tolerant — a lineage carrying neither issues no git command. The in-flight suppressor stays keyed on the compactor, exactly: a reviewer forks at the same boundary as its sibling, so a reviewer in flight implies a compaction in flight; the residual — a reviewer outliving its sibling's landing — is priced at one overlapping reviewer and bounded by the clock. ARCH §2.7 and `docs/DESIGN_LEARNING_LOOP.md` §9 amended [bl-e6ed]
- Ship workspace skills in the config lineage: a skill directory committed at `skills/<name>/` is the workspace's own, the config-authoring snapshot describes it beside the install pool's and refuses a name the pool already holds, `skills/archived/**` is described nowhere, the dispatch commit drops the lineage's bodies from a forked tree while leaving an agent's elected ones, and `load_skill` resolves the followed config commit before the pool — declining a name neither home holds by naming both [bl-28e2]

## [0.0.7](https://github.com/mudbungie/litany/compare/litany-v0.0.6...litany-v0.0.7) - 2026-09-03

- **the pinned adapter moves to brazen 0.0.8, which names the headless sign-in a provider row serves.** brazen's `[provider.oauth]` table replaced `device_url` with `device = { url, style }` and `bz --list-providers --json` gained a `device` column carrying that style (`codex`, `rfc8628`, or absent) — a flow VARIANT selected by row data, because OpenAI's own device-code endpoint does not speak the RFC 8628 grammar. litany authors no oauth row and reads no column but `name` off that listing, so nothing here changes behaviour: the bump is the chain's middle link, taken so a consumer pinning both crates can resolve exactly one brazen (the exact pins make litany's `brazen = "="` line the gate on every downstream bump). Cargo.toml is the pin's one home and the README's spellings derive from it [bl-8daa]

## [0.0.6](https://github.com/mudbungie/litany/compare/litany-v0.0.5...litany-v0.0.6) - 2026-09-01

- **role config gains `priority:` — the assignment asks the provider's priority lane, and the pinned adapter is brazen 0.0.7.** A role's `providers.yaml` assignment may now carry `priority: true`, which rides every one of that role's model calls as the canonical `service_tier` knob brazen 0.0.7 lifted (its fifth: one processing-lane intent, per-dialect wire shapes). The pin moved `=0.0.6` → `=0.0.7` to reach it — the knob is a typed field, and shimming it through brazen's fail-open `extra` map is exactly what the typed-request discipline exists to prevent (ARCH §4.4). The config's word is **priority** and stays an intent: `service_tier`, `flex` and `batch` are provider spellings that never leave the adapter, and the Anthropic asymmetry is the adapter's to carry (Anthropic has no request-side priority *demand* — priority there is org provisioning, so the intent projects to their `"auto"`, which spends provisioned capacity and falls back to standard). It is a **checkbox, not a tri-state**: `false` and omitted are one fact, the knob unset and the provider's default lane governing, so no config makes litany *demand* the standard lane — a different intent no key expresses. The shape is `effort:`'s (bl-acba) exactly, carried through `RoleAssignment` → `WorkerConfig` → `Resolved` → `canonical::build_request`, so follow-the-tip (bl-403b) makes it switchable mid-work for free: checking the box moves every following agent onto the lane at its next step boundary. ARCH §4.3/§4.4; `schemas/providers.json` regenerated [bl-f587]
- **role config gains `effort:` — the role assignment carries a reasoning-effort level to the adapter on every model call.** A role's `providers.yaml` assignment may carry `effort: low | medium | high`, the canonical vocabulary the adapter lifts (per-dialect wire shapes — OpenAI `reasoning_effort`, Anthropic `thinking.budget_tokens` — stay inside brazen). It rides every model call's canonical `reasoning` knob and is omitted when the assignment omits it, leaving the adapter's own default. Request composition split out of `model_call` into `src/prompt/dispatch/canonical.rs`, which owns what every attempt sends while `model_call` keeps the attempt loop, the retry classification and the stream framing. Because control follows the tip (bl-403b), an `effort:` edit reaches every following agent at its next step boundary [bl-acba]

## [0.0.5](https://github.com/mudbungie/litany/compare/litany-v0.0.4...litany-v0.0.5) - 2026-09-01

- **the in-process root loop resolves config at every step boundary, not once per exchange.** ARCH §2.2's rule since the 2026-09-01 ruling is *"control resolves, at every step boundary, from the followed config commit"*, and `litany prompt`'s loop did not: it resolved once, against the fork point, before its branch existed, and then ran the whole first exchange — an unbounded number of steps — on that one answer. Every *later* exchange is advance-driven and was already per-hop, so the gap was exactly a fresh root's first exchange, and it swallowed both rulings at once: a `litany config` edit (bl-403b) and a `litany workflow` mark (bl-f928) alike reached the agent only when some later hop happened to drive it. The loop now calls the same `resolve::resolve_worker` the hop calls, against the same `ConfigSource::Agent`, at the top of each iteration — soul, model binding, retry policy, budgets, grant, manifest rules and workflow re-read together, and the terminal-lifecycle bindings taken from the last boundary rather than the first. Step 1 keeps the caller's own resolution, which *is* step 1's boundary, so nothing resolves twice. A step boundary now pays a config read and the §4.4 load-time version guard, exactly as an `advance` hop already did. `run_exchange` moved into `src/prompt/dispatch/exchange.rs` (the module root is now declarations and re-exports) and its two termination flags collapsed into the epitaph the loop breaks with [bl-e580]
- **workflows are tested against each other in one invocation: `agent-eval run --config` repeats.** The switchable workflow (bl-f928) exists to be optimized, and the runner now performs the comparison it was switchable for: several `--config` names run the same suite under each experiment — the first is the baseline — and print the bl-36fa baseline → candidate comparison per later variant, pass@1/pass@5 and efficiency side by side. What one invocation buys is the controls: every reproducibility input other than the experiment (suite, revision, starting fixture, driver + version, runs per task) is given and probed once, so the variants differ in exactly the workflow, held equal by construction; a repeated experiment name is refused, per-variant run and failing-run-archive directories are namespaced by experiment, and `--record` becomes a directory of per-variant `<experiment>.json` records, each an ordinary `compare` input. `compare` gains a `controls:` line deriving the same question for records from separate invocations — what differed is named, never refused, since cross-time and cross-harness comparison remains its charter. One `--config` is byte-for-byte the prior contract. Filed: paired per-task significance on the delta (bl-a35e), the mark-schedule experiment axis (bl-0003), interleaved variant scheduling (bl-b653) [bl-f838]
- **`litany prime` seeds the named default into the workflow template pool: `workflows/basic-agentic-loop.yaml`.** ARCH §2.2 has the config root's `workflows/` as the pool config commits are authored from, and prime founded it empty — so the **basic agentic loop**, the default the 2026-08-31 ruling named, existed only as bytes frozen inside each workspace's `config/default` and had no file an operator could read, copy, or fork a variant from. It is seeded from the *same* embedded asset the `litany new` freeze reads (`template/workflow.yaml`, via `crate::template::TEMPLATE`), not embedded a second time, so the pool entry and the freeze are one declaration rather than two that can disagree. Seed-if-absent like every other entry, so a curated file survives a re-prime; the `litany new` path and the workflow's own bytes are unchanged [bl-fcd8]
- **the built-in tool set is readable on the command surface: `cmd::BUILTIN_TOOLS`.** A host that installs a `ToolInjection` answers every invocation itself (the router's scope is total, bl-a00a), so it re-enters this engine's own front door — `<driver_target> tool <name>`, ARCH §3.3's third resolver hop — for the names the engine implements. Which names those are was crate-private (`prompt::tool::builtin::NAMES`), so the composing host restated them as string literals of its own, and no gate on either side of the crate boundary could see that restatement go stale: an eighth built-in would simply refuse on a host that never heard of it, in a voice that reads as the host's. The const is now re-exported beside the injection seam it is the companion fact to, for the same reason that seam is re-exported — the halves that consume it are below the surface and may not name `crate::cmd`. Behaviour is unchanged and a host keeping its own list is not broken; it gains the option of asking. One list still: the export, the unknown-tool decline and `litany tool --help` read the same const [bl-4cbb]
- **the conversation is no longer pinned to its fork config: resolution follows the governing lineage's current tip at every step boundary.** Operator ruling 2026-09-01 ("the conversation should not be pinned! configuration should be changeable at any time, on any turn"), motivated live: a workspace's roles moved off a dead provider row and every running conversation kept refusing on it until hand-retargeted, with no surface saying it was pinned. `workspace::current_config` derives the **followed config commit** — the governing ancestry query, then the one config head standing over it (distinct-tip rule); diverged lineages hold the agent on its fork commit with a loud per-step `litany: notice:` line until `litany retarget` settles the lineage. Resolution, the §6 dispatch budget gate, the dispatch role-validity check and retarget's no-op comparison all read it, so a `litany config` edit reaches every running agent on the lineage at its next step — no re-fork, no per-agent act — and only a step in flight finishes on the config it started with. **Retarget is re-scoped, not deprecated**: it changes the *lineage* (or settles a diverged one); a same-lineage advance needs no verb. The workflow mark composes as designed — it wins over the followed tip, a pin as well as a switch. What pinning remains is named and priced in `docs/DESIGN_CONFIG_FOLLOW.md` (step in flight, the mark, the dispatch-time descriptions cut → bl-37cd, per-step policy provenance → bl-e4a0); every test that pinned the freeze is inverted to pin the ruling, never deleted [bl-403b]
- **the workflow is switchable on the fly: the standing workflow mark, the `litany workflow` verb, and the basic agentic loop named as the shipped default.** The engine operates by workflows — the config's `workflow.yaml`, the named declaration of what happens at every step — and the workflow is the one control fact with an exit of its own from the config freeze (operator ruling 2026-08-31): `refs/litany/workflow/<agent-id>`, a standing per-agent ref naming the config commit whose `workflow.yaml` governs from the agent's next step boundary on. Resolution answers the workflow question with one derivation — nearest mark on the agent's descent, else the governing config commit, which is every unmarked agent's byte-for-byte pre-mark path — so writing the ref *is* the switch: no re-fork, no rebase, no branch written, effective at the next hop because resolution runs fresh there. `litany workflow <workspace> <agent> [--config <name> | --clear]` writes and removes it, refusing before the mark (lineage exists, target head's `version` and `workflow.yaml` parse); the dispatch budget gate reads the same derivation off the dispatching branch so fork-time and step-time ceilings are one answer; and the shipped default is *named* — the **basic agentic loop**, `template/workflow.yaml`, unchanged by a byte. ARCH §6 *The workflow mark*, `docs/DESIGN_WORKFLOW_SWITCH.md`, taxonomy §1 records the term's reconciliation [bl-f928]

## [0.0.4](https://github.com/mudbungie/litany/compare/litany-v0.0.3...litany-v0.0.4) - 2026-08-30

- **a compaction in flight suppresses the next checkpoint, so one span no longer buys two compactors.** The clock measures from a landing (the branch's founding commit or its last compaction base), and a compaction that has been *dispatched* has landed nothing — so the next step boundary computed the same span, saw the same count, and fired again: two compactors were observed dispatched off one branch eight seconds apart on a twelve-step conversation, both a full model loop at the compactor's model, only one able to land. `CheckpointState` gains `compaction_in_flight` and `due()` answers `false` on it ahead of the config, under every trigger and the agent-elected flush alike, exactly as the compactor exclusion does. It is a derivation and not a stored flag, assembled from three facts that already have single homes: the hyphenated descent that names a child, the dispatch commit subject that names its role, and the `refs/litany/returned/<child>` mark every result deposit writes. All three are readable from the branch's own worktree, so `state()` needs no workspace path — `workspace::agent_ids_at` is the existing registry query asked from a checkout. The collision half is **recorded rather than built**: two passes racing to one `summary/<NNN>.md` cannot both land, because the first landing rebases the second's compaction point out of the branch and the second is then superseded — the late lander is refused, the path is not versioned, and nothing is last-write [bl-b9f0]
- **a compaction pass may no longer shed its own product: the summary it just wrote is not compaction-eligible.** A live compactor called `write_summary`, got back `summary/001.md`, and had `mark_for_deletion` of that same path accepted seconds later through the other half of its own tool pair; the landing admits the summary and the deletions and nothing else (ARCH §2.6), so it would have squashed the whole compaction span into a base holding no record of it — the branch's uncompacted content gone and no summary of it. The damage did not land only because a second compactor's base superseded that one. `not_compaction_eligible` — the one predicate the dispatch entry and the system slot's files already run through — gains this third class rather than a second mechanism, and it is deliberately *not* a blanket `summary/**` refusal: superseding an earlier pass's summary is what the shipped soul instructs and the only thing bounding the chain. The class is *this run's* output, read at the anchor the landing already classifies the product by — what changed after the compactor's own dispatch commit, against the index, which is exactly what a `git rm` could carry away. The predicate takes the compactor's branch id, carried down from the `LITANY_CONV_BRANCH` the built-in already read. The compactor is told, on bl-898f's reasoning that a refusal nobody stated arrives as a surprise: both the shipped soul and the procedure-generated boilerplate goal now name the decline and its counterpart, so "your own summary, not the directory" reads as a distinction rather than a ban [bl-c7bb]
- **the injection seam hands its consumers the two facts they own: `tools()` is asked per assembly for a named agent, and `RoutedCall` carries the caller's resolved cwd.** `ToolInjection::tools(&self, workspace, agent)` — the same two discriminants every routed call already carried reach the declaration half, because a request is always assembled *for* one agent and a host whose declared set is per-agent state (a loaded-tools document keyed by agent) otherwise had to guess the agent from its own argv, which a verb that mints its agent cannot do: the first driver of every conversation declared nothing for its whole drive, so a load answered "callable from the next step on" and the grant gate then declined every call of the loaded name. `ToolExecutor::injected` and `dispatch::tools::injected` take the same pair, handed over at all four call sites from the step's own `repo`/`conv_id`. And `RoutedCall::cwd` is the caller's resolved working directory — the `cd` mark if live, else the worktree, the very value `prepare` already computes for the spawning backend — so a router shipping a worktree-subject tool to a remote executor can put the subject's location on the invocation instead of re-deriving this crate's own mark. The injection object stays per-process (`docs/DESIGN_TOOL_INJECTION.md` §7 amended); what is per-agent is the question [bl-ddaa]
- **the disclosure gate reads the agent-session URL form, and the ruling that bans it is stated where the published-text rules live.** `session-artifact` gained two alternatives — the missing bare-id prefix and the code-session URL path shape, which catches an id under that path whatever its prefix — each with its own fixture line, so a dead alternative cannot hide behind a live one, and `clean.txt` gained the near-miss that must keep not firing. The form was found in a pull-request body on the seat repository, where it is permanent (the forge serves `refs/pull/<n>/head` forever) and where the rule table, a near-byte-identical port shared by four repositories, read it as clean. `AGENTS.md` now carries the standing ruling: pull-request titles and bodies, issue text, review comments and release notes never carry an agent-session URL or a conversation identifier, and the harness convention of appending one to a pull-request body is overridden here — no gate can reach a pull-request body, so that half is the author's [bl-1408]

## [0.0.3](https://github.com/mudbungie/litany/compare/litany-v0.0.2...litany-v0.0.3) - 2026-08-30

- **cross-produce the macOS artifacts from the same container line as the
  Linux image: `make mac-artifact` emits the `aarch64-apple-darwin` `litany`
  and the `bz` at the pin.** The toolchain is `zig cc` via `cargo-zigbuild`,
  both pinned (zig by version and sha256); osxcross is refused because Apple's
  *Xcode and Apple SDKs Agreement* forbids both redistributing the SDK (§2.7)
  and running any part of it on non-Apple-branded hardware (§2.5), so there is
  no lawful operator-supplied-path version of that arrangement either. The
  cross toolchain ships libSystem and no framework stubs, which cost one
  dependency edge and gained a smaller graph: `chrono` narrows from `clock` to
  `now` — the crate uses `Utc` only — dropping `iana-time-zone` and four other
  crates from the lockfile, and with them the CoreFoundation link that had
  made the build unportable. `scripts/mac-verify.sh` reads each produced
  Mach-O (architecture, filetype, `LC_BUILD_VERSION`, code signature, every
  `LC_LOAD_DYLIB`) rather than trusting the build, and refuses five malformed
  inputs first; nothing is executed, and the README says exactly what that
  leaves proven. [bl-c2b9]
- **decline a compactor's nomination of `goal.md`, `soul.md` or `name`, the
  same way the dispatch entry is already declined.** A compactor writes its own
  three at its dispatch commit, so nominating one afterwards is a deletion
  inside the `dispatch..tip` range the landing classifies as the compactor's
  product: it landed as a `git rm` against the *dispatching* branch, which
  would then keep stepping with no goal, no soul or no identity line on every
  later model call. Never observed in the wild, and closed on the same
  knowable-from-the-path argument the dispatch entry was. One predicate, not
  two — `is_dispatch_entry` became `not_compaction_eligible(path) ->
  Option<&'static str>`, naming which rule fired, and
  `Error::DispatchEntryNotEligible` became `Error::NotCompactionEligible {
  path, what }`. The system slot's file set also gains one home
  (`dispatch::step_commit::SYSTEM_SLOT_FILES`), read now by the three rules
  that had each spelled the triple out. [bl-541b]

- **give every operator notice on stderr the stable prefix `litany: notice: `.**
  A driver's stderr carries two populations a reader cannot tell apart: the
  Ok-path declines (a compaction landing declined or superseded, a budget stop,
  an accepted-crash launch note, a retarget decline, a settled crashed tool
  window, a budget-refused procedure dispatch, a `setpgid` that did not take)
  and whatever a dying process writes on its way out. A consumer capturing
  `steps/<agent>/driver.log` had to separate them by matching the prose, which
  broke on every rewording. The prefix is the contract — a line carrying it
  means the process continued and its exit code is untouched — and the sentence
  after it stays free prose. One home (`src/prompt/notice.rs`), one emitter
  (`notice!`), so a site cannot misspell or forget it. Exit codes and a verb's
  own confirmation to a present operator are unchanged. [bl-9495]

- **record the compactor-pair ruling in `docs/DESIGN_TOOL_INJECTION.md` §7:
  the host answers `write_summary` / `mark_for_deletion` itself, as engine
  acts.** The bullet had listed three candidates and read as open long after
  the composer adjudicated it (yog `docs/REMOTE.md` §5.4, landed against the
  0.0.2 pin). It now carries the answer, the subject-locality reasoning it
  follows from, and the residual a composing host must know: the built-ins
  read the calling agent's identity from the **process** environment, so a
  linked host still has to re-enter `<driver_target> tool <name>` as a child
  to carry a per-invocation identity. No code changes — the surface the
  ruling uses is the front door that already exists. [bl-43aa]

- **gate the image the way the commit is gated: `make image-scan`, and it runs
  as the last step of `make image`.** `make leak-scan` reads the git index, so
  nothing had ever read what a `podman push` would publish — the build context
  as the engine receives it, the base layers, the package index, or the image
  config. The scan reads three surfaces with the same `scripts/leak-rules.sh`
  table, sourced and never copied: every file whose bytes differ from the
  pinned base at that path, that image's `Env`/`Label`/history, and the
  symlinks in between. The distro floor is **accounted for rather than
  exempted** — apk's own ownership ledger says which package owns each of the
  files `apk add` left, and everything else above the base is this repo's.
  Findings locate and never reprint; unreadable is rejected, not skipped, with
  the expected binary set derived from the Containerfile's `COPY --from=`
  destinations instead of typed. Both directions, because a scan that has
  stopped matching passes everything forever: the self-test layers a fabricated
  secret into a file, another into an `ENV` and an undeclared binary beside
  them, and requires all three findings before the real image is scanned. This
  is the condition the registry ruling came with (yog `docs/DESIGN.md` §10.1):
  `ghcr.io/mudbungie/litany`, pushed only from the release workflow at tag
  time, immutable version and digest tags, never a moving `latest`. [bl-f963]

- **ship as an OCI image: `Containerfile`, `make image`, and the XDG roots it
  mounts.** A fourth install route, for a box that takes images rather than
  binaries. Two stages: the build runs under the toolchain
  `rust-toolchain.toml` pins — checked against the base image inside the build,
  so the `FROM` tag cannot drift from the pin — and the runtime layer carries
  only what the engine execs, which is `git`, `sh`, `bz` and `litany` itself.
  That list is why `FROM scratch` is wrong here whatever the static-musl
  linking story says, and the reasoning sits in the file beside each entry.
  `bz` is installed at the pin read out of `Cargo.toml`'s `brazen = "="` line,
  because a route that shipped the engine without the adapter would not be an
  install route. **The image carries no harness state:** it sets the XDG
  variables and provisions nothing under them, so both roots are mounts, and it
  deliberately does not run `litany prime` — seeding into a layer puts the one
  state litany owns where a mount cannot replace it. `make image` autodetects
  podman or docker and tags from the crate version; it pushes nothing and there
  is no `push` target. [bl-6467]

## [0.0.2](https://github.com/mudbungie/litany/compare/litany-v0.0.1...litany-v0.0.2) - 2026-08-29

- **the seam inverts: the router answers every tool invocation, and the
  driver's local executor is deleted.** `route()` returns a `RoutedCapture`
  rather than an `Option`, so its scope is total — a name the host does not own
  is a refusal the host renders in band, never a hand-back to the three-hop
  binary resolution. The binding therefore picks one execution pipeline for the
  whole process (an installed injection routes every tool; no injection spawns
  every tool), leaving no per-invocation choice for two adjudication stories to
  hide behind. The executor still owns everything around the answer — it lands
  `input.json` and resolves the caller before either backend, then renders the
  envelope, maps `is_error`, applies the bounded projection and writes
  `output.json` — and both backends now produce the same `RoutedCapture`, so
  that is one implementation instead of two that must agree. The exec binding
  keeps its spawn, priced in `DESIGN_TOOL_INJECTION` §3.4 [bl-a00a]
- make `promote-changelog` era-aware at the bl-2f58 rename fence. Its duplicate
  guard matched a bare `## [x.y.z]` heading, which the lernie era already
  supplies for every number up to 0.0.11 — so it would have refused those
  litany versions forever — and its compare link named bare `v<prev>...v<version>`
  tags while litany-era tags are `litany-v<version>` (`release-plz.toml`'s
  `git_tag_name`), so the link would have pointed at two tags that do not
  exist. A heading's compare URL is now the era predicate, defined once and
  used by both the guard and the previous-version read; the workflow header's
  stale `v<version>` tag spellings are corrected with it [bl-4afc]

## [0.0.1](https://github.com/mudbungie/litany/compare/v0.0.11...litany-v0.0.1) - 2026-08-29

- **The engine crate is renamed `lernie` → `litany`, and the `lernie` name
  passes to a sibling component at a version fence.** Under the four-component
  split (yog the server, lernie the seat, litany the engine, thrall the foot),
  this crate — the agent-loop engine — continues its line under the name
  `litany`. **The engine's line under the name `lernie` ends at 0.0.x; a
  `lernie` release numbered 0.1.0 or above is a different component, the
  seat.** That version fence is the only rule that disambiguates the two eras
  of the name on crates.io; read a `lernie` version against it before assuming
  which component you have. The rename carries three durable-state surfaces
  with it, and each is a migration for an existing install:
  `LERNIE_HOME` → `LITANY_HOME`; the XDG harness roots
  `$XDG_CONFIG_HOME/lernie` and `$XDG_DATA_HOME/lernie` → `.../litany`; and the
  in-workspace mark namespace `refs/lernie/*` → `refs/litany/*`. Every other
  `LERNIE_*` variable is renamed likewise — of these, **`LERNIE_CONV_REPO` and
  `LERNIE_CONV_BRANCH` are a published contract to operator-authored tool
  scripts** under `<harness-root>/tools/`, so a script reading them by name
  must be updated to `LITANY_CONV_REPO` / `LITANY_CONV_BRANCH` or it will read
  an unset variable. The reasoning, the full surface census and the migration
  recipe are in `docs/DESIGN_ENGINE_RENAME.md` [bl-2f58]
- Bump the brazen pin to =0.0.6 so litany publishes ahead of its downstream [bl-8ba7]

- Scrub the live operator home path from docs, adopt the leak-scan disclosure gate (rules table, scanner, fixtures, `make leak-scan` in lint, daily `store-scan.yml`), and except GitHub's own noreply committer addresses from the personal-email rule [bl-d0d1]

### Changes
- **bill a cached prompt slice once, not twice, when deriving §6 spend.** The
  derivation summed all four brazen `Usage` counters, which is right only where
  they are disjoint slices — true on Anthropic, false on the OpenAI-shaped and
  Google decoders, whose prompt counter already *contains* the cached one
  (`prompt_tokens` ⊇ `prompt_tokens_details.cached_tokens`, `input_tokens` ⊇
  `input_tokens_details.cached_tokens`, `promptTokenCount` ⊇
  `cachedContentTokenCount`). A step's tokens are now `max(input, cache_read +
  cache_write) + output`: exact where the slice is contained, a floor where the
  counters are disjoint, plain `input + output` where no cache counter is
  reported. The old sum inflated with the cache hit rate — worst exactly where a
  long conversation is cheapest, measured at +25% over one agent tree — so a
  declared `max_total_tokens` ended conversations well before the number it
  reads. Which counters overlap is the adapter's fact, not the harness's; the
  fold collapses back to a plain sum if brazen ever guarantees disjoint slices
  (filed there as brazen bl-d192) [bl-68f5]
- **the armed commit-identity guard judges a `Co-Authored-By` trailer by the
  identities it names**, instead of refusing every trailer outright. The
  blanket rule contradicted the guard's own CI-bot allowance: GitHub's merge
  button stamps `Co-authored-by: github-actions[bot]` onto a squashed release
  PR, so the identity release-plz authors as was allowed in the author slot and
  refused in the trailer of the same commit — `v0.0.11` then failed the guard
  on the one machine that arms it, reddening every close there regardless of
  what was being closed [bl-68f5]
- **keep the conversation's opening prompt through a compaction.** The first
  prompt was written to disk twice at dispatch — as `goal.md` (ARCH §2.8) and,
  through the front door, as the dispatch entry `messages/001-…` (§2.11) — and
  the compactor's own goal quotes `goal.md` verbatim, so the one transcript
  entry a model told to nominate superseded files reads as pure duplication was
  the one the operator reads. It was nominated, marked and squashed away on
  every compacted branch; later user messages have no duplicate and always
  survived. **The goal is not compaction-eligible** (§2.7): `mark_for_deletion`
  now declines the dispatch entry in-band, at the nomination, so nothing is
  staged and the compactor's summary is never premised on a deletion that did
  not happen. The duplication itself stands — it is one input projected into two
  places by one dispatch, neither ever rewritten — because a `goal.md` derived
  from the transcript would change identity the moment compaction shed an early
  entry. [bl-898f]
- **ship the workspace template with no `budgets:` block**, so a new workspace
  is unbounded on tokens, wall *and* depth (operator ruling 2026-08-16). The
  ceilings that shipped — 2,000,000 tokens, 3600 wall seconds, depth 4 — are a
  *whole-tree* allowance a root and its entire descent share, so they bind far
  earlier than the numbers read and ended ordinary agent trees that were
  working correctly, `max_wall_seconds` worst of all. The remedy is off, not
  generous: raising the numbers moves the same cliff. Config deletion only —
  an absent block and an absent key already read as unbounded with no
  compiled-in fallback, so no code path changed and the bounded shape stays
  fully supported and tested. **Existing workspaces keep their ceilings:** a
  workspace freezes its own `workflow.yaml` in its config commit at creation
  and nothing re-reads the template into it, so the exits are the ordinary
  config ones — `lernie config` to author a commit without the block, `lernie
  retarget` to move a running agent onto it [bl-8dea]
- **a minted agent name is now two words in PascalCase** (`PeachHollow`), not
  one lowercase word: a lone common noun in a conversation row or a `lernie
  list` line reads as a word that happens to be there rather than as a name.
  The mint's pool becomes the ordered pairs of *distinct* wordlist entries —
  `n * (n - 1)`, 292,140 names off the same 541 words — which is the index
  space widened rather than a second draw, so the pure single-draw scan, the
  wraparound collision retry and the exact exhaustion bound are untouched and
  no second wordlist exists to drift. The wordlist data is unchanged (its
  count-and-digest approval pin still passes byte-for-byte). The pair walk is
  deliberately not uniform — a collision steps to the next second word, not to
  a fresh random pair — exactly as the one-word walk was not uniform over
  words; uniqueness is the occupied-set check's, not the generator's. A
  supplied name is unaffected: PascalCase already passed every
  `require_available` gate, and a minted name now carries no hyphen at all, so
  it can never be misread as two segments of an id's hyphenated descent
  [bl-79a2]

### Fixed
- Resolve the changelog guard's last-release tag by nearest reachable `v*` tag
  rather than `git describe`, whose committer-date walk answers three releases
  back under date skew and false-fails the guard on ancient deliveries
  [bl-d11e]

## [0.0.10](https://github.com/mudbungie/lernie/compare/v0.0.9...v0.0.10) - 2026-08-15

### Fixed
- Judge the §2.3 tool pairing over the whole alternation when deriving a hop's
  warrant, so delivered mail behind a crash-orphaned tool window no longer
  masks the unpaired decline into an eternally provider-rejected model call
  [bl-15f0]
- Settle a markless unpaired trailing window at the drive boundary, before
  delivery: a crashed executor's window gets an in-band died `tool_result` per
  unanswered id, so an ordinary deposit revives the branch instead of meeting
  the unpaired decline forever; only the buried pre-settlement form still
  declines [bl-4187]

## [0.0.9](https://github.com/mudbungie/lernie/compare/v0.0.8...v0.0.9) - 2026-08-14

### Changes

- a **linked binding can now inject tools of its own**: `cmd::Fx` gains an optional `tool_injection`, one object carrying both halves — the tool definitions to declare and a router consulted ahead of the ARCH §3.3 binary resolution, answering the invocations it owns and declining the rest. Both halves ride one object because either alone is a defect (a tool declared and not permitted is announced and then refused; one permitted and not declared is never called), and the declaration is read off the **executor** — the thing that will answer the call — so prompt assembly, the grant gate and the router cannot disagree. A routed invocation is indistinguishable downstream from a spawned one: the router answers in the stdio contract's own vocabulary (stdout, stderr, exit code), so the result envelope, `is_error`, the bounded projection and the `input.json`/`output.json` record are the same code, and the record stays the executor's to land rather than an obligation exported to the host. What the router owes — its own deadline, a vanished endpoint rendered as a non-zero result rather than a hang, an eye on the cancel flag — is stated at the contract, since it runs on the executor's thread where no SIGTERM cascade reaches it. Contained by construction: tools are individually named (never a multiplexer, the `docs/DESIGN_MCP_BRIDGE.md` §6 ruling now binding on the host), the set changes only by the embedder's act so ARCH §5.5's prompt-cache discipline holds, and the tool control still adjudicates every invocation before anything is routed. No new verb and no new config key. The compactor's own injection was generalized into the same mechanism — `compactor::builtin_tool_schemas(role)` returns the injected list and the separate names half is deleted, one list read two ways instead of two functions held in step by a test. Design record: `docs/DESIGN_TOOL_INJECTION.md` [bl-9001]

## [0.0.8](https://github.com/mudbungie/lernie/compare/v0.0.7...v0.0.8) - 2026-08-13

### Changes

- **the agent-name pool was CC BY 4.0 data in an MIT package, and it minted hostile names.** `src/workspace/agent_name/mint/words.txt` was 7,395 words derived from EFF's Long Wordlist, with its CC BY 4.0 attribution riding into the binary while `Cargo.toml` and `LICENSE` told users MIT-only — and it carried `carnage`, `cruelty`, `evil`, `humiliate`, `traitor`, `wrath` and their kin, two of which were minted as real agent names. It is replaced — not filtered, since a filtered copy is still an adaptation and still owes the notice — by 541 words authored for this repository from scratch: concrete, neutral, everyday English (weather, landscape, plants, food, materials, colours, tools, instruments, buildings, animals, textures, crafts), no third-party corpus behind them, covered by the crate's own licence, so the package metadata is now the whole truth. Sized for human review rather than entropy: the occupied set the pool must out-size is one workspace's living agents, a collision costs a scan step and exhaustion is loud, so the binding constraint is that a person can read the list end to end. The approved set is pinned by count *and* digest, and a new semantic-safety test bans a harm-stem vocabulary by substring and a personal-identity list by exact match — the previous tests asserted character shape, uniqueness, `unknown`, and count, and nothing about meaning [bl-b59c]
- **the compaction clock never fired.** `compactor::checkpoint::origin` founded a branch by the `[<agent-id>]` tail alone, and the executor's own transcript commits end in that same tail (`transcript NNN: <origin> [<agent-id>]`), so `git log -n 1` answered with the newest transcript commit instead of the branch's dispatch commit: `commits_since_checkpoint` read 0 or 1 forever, `every_n_commits` never reached its threshold and `every_t_seconds` measured from the wrong commit, and the compaction span's lower bound was mis-derived where no base had landed. The founding pattern now has one home — `role::founding_pattern`, matching the two dispatch subjects exactly (`^(dispatch: .+|step 001: dispatch) \[<id>\]$`), shared by `role::founding_sha` and the clock — so the retarget landing and the checkpoint cannot drift apart. The suite was green because the checkpoint tests used synthetic subjects carrying no tail; the regression pin now builds a branch with production subjects [bl-89f7]

## [0.0.7](https://github.com/mudbungie/lernie/compare/v0.0.6...v0.0.7) - 2026-08-11

### Changes

- back-fill the eight `[Unreleased]` bullets the 0.0.7 window was missing (bl-c3c5, bl-7935, bl-a4d5, bl-32c9, bl-7173, bl-4ae6, bl-ec74, bl-3361), and **guard the convention so this is the last time**. `CHANGELOG.md` is the only changelog authority — release-plz never writes it, and a docs-only delivery is invisible to generation in principle — so the hand-kept list is load-bearing, and a convention nothing enforces drifts: bl-0b1f back-filled 24 missing bullets and eight more went missing in the very next release window. `tests/changelog_completeness.rs` now asserts that every `[bl-xxxx]` id on `main` since the last `v*` tag appears in `CHANGELOG.md`, exempting what the changelog header already calls *process, not product* — gate closes and the `make promote-changelog` release-prep landing — plus subjects carrying no id at all (merges, release-plz's version bump). It reads the whole file rather than the `[Unreleased]` section alone, so it keeps holding across `make promote-changelog`, and it fires only after a delivery has landed — blocking the next close, never the work that missed its bullet [bl-d92b]

- record the design for **cryptographic agent attestation** in `docs/DESIGN_AGENT_ATTESTATION.md`: per-agent keys, executor-mediated signing, and an inference-log witness. A design record, not an implementation — no lernie code exists or is scheduled [bl-c3c5]

- drop two stale tracking claims that outlived their balls: ARCH §3.3 and `prompt/dispatch/tool_step/multi.rs` both cited bl-a690 as the follow-on that would build a deferred piece, and it was closed unbuilt. §3.3 now states the deferral as a **standing position** and `multi.rs` cites the section rather than asserting a ball. Design reasoning unchanged in both; prose and comment only [bl-7935]

- the `dispatch` tool's own surfaces claimed a subagent was less than an agent, and three of the claims were mechanically false: the `goal` field promised "the terminal compacted result" (terminal compaction is deleted, ARCH §2.7 — the dispatcher receives the child's own terminal response with its epitaph) and was silent on the child being addressable while it runs, which reads as a one-shot fork; the `role` field said "v0.4 Phase 2 supports worker" against an open role set (§4.3 enumerates no names), as did `skills/dispatch/SKILL.md`; and "per-conversation spend limits" advertised a per-agent allowance where the mechanism is one frozen whole-tree ceiling with no per-dispatch inheritance. Fixed at each doc comment's source (`config::workflow`, `prompt::dispatch::resolved`, `prompt::budget`) and regenerated, with `template/workflow.yaml` stating the tree-wide rule outright. The operator ruling stands: **an agent is an agent** — "subagent" is a relational word, and what the taxonomy refuses is the *category*, not the term [bl-a4d5]

- `docs/DESIGN_MCP_BRIDGE.md` §9 cited bl-8925 as a filed follow-up; the ball was closed unworked on 2026-08-06. §9 now records it as filed-then-closed-unworked and states plainly that no bridge was built and no MCP server has been round-tripped. The ruling, the refusals and the §7 spec are unchanged [bl-32c9]

- ARCH §3.3 and `install/tests/toolspec.rs` used bare "per-call" for the `cd` working directory — the tool-interaction sense §2.1 bans, in the document that states the rule. Both now read "per-tool-call" [bl-7173]

- ARCH §6 never spelled out the `max_depth` boundary, so how far a child's own children may go was defined by an implementation guess in `budget/mod.rs` that no test meant to guard. §6 now carries it: depth counts dispatches from the root agent (root = 0), `max_depth` is the deepest allowed depth, exhaustion is strict (`depth > max_depth`), `max_depth: 0` means root-only, and an agent at `max_depth + 1` makes no model call at all — with a companion paragraph on why it matters (an agent is an agent, so the ceiling is the tree's one sanctioned circumscription on a child dispatching children, and it bounds depth only, never breadth). The dispatch gate names the same predicate applied to the prospective child. `prompt/tests/budget_depth_boundary.rs` pins the off-by-one at the real child hop; flipping the check to `>=` fails it [bl-4ae6]

- `multi_tool`: **let the envelope assert parallel execution**. The agent, not the harness, knows whether its inner invocations collide, so an envelope may now say `execution: "parallel"` and the harness classifies nothing and verifies nothing. Concurrency lives in the executor: `ToolExecutor` gains `execute_all` with a serial default, which `SpawnTool` overrides by splitting each invocation into prepare / spawn-and-capture / finish and overlapping only the middle phase — so nothing self-dependent crosses a thread boundary and `Clock`, `GitRunner` and `PathLookup` keep their lack of a `Sync` bound. The fan gates every entry before any runs, then hands the survivors over together; results render in list order, `on_failure` is not consulted under parallel, and an inner `cd` and same-path writers stay legal and unpoliced [bl-ec74]

- sweep the tool-call sense of bare "per-call" tree-wide to "per-tool-call", and the model-call sense to "per-model-call" — ~15 further sites the bl-7173 pass did not reach, across ARCH, `USER_STORIES.md`, the README, `prompt/tool/**`, `dispatch/tool_step*`, `adapter.rs`, `TAXONOMY.md` and four test files, leaving the four sanctioned sites untouched. Two corrections beyond the rename: `SpawnTool`'s doc claimed it was "constructed per-call by the loop … scoped to one invocation" when it is constructed **once at the executor's entry point** and scoped to one step loop, and `DESIGN_AGENT_ATTESTATION.md`'s "first call only" rule was the same banned sense, now "first model call only" [bl-3361]

- add `lernie retarget <workspace> <agent> [--config <name>]` — the one exit from ARCH §2.2's config freeze, which until now had none: an agent forked off a config commit was welded to it for life, so an operator who fixed an expired model id watched the very next step dispatch the old one and the only alternative was abandoning the conversation's whole history. The verb writes a **ref mark**, `refs/lernie/retarget/<agent-id>`, at the target config commit and moves no branch; the agent's **own executor** consumes it at its next `advance` step boundary, so §2.3's single-writer invariant is untouched. The landing is a **re-fork**, not a merge and not a graft — the compaction landing's own two moves: a newly minted dispatch commit parented on the target, with everything config-shaped re-derived there (the §3.3 descriptor cut, the control-file removal, the pinned soul) and the old subject kept verbatim, then the agent's own post-dispatch commits replayed on top. `governing_config` — an unchanged, pure ancestry query — answers the target afterwards, with no new stored fact anywhere. The replay is now shared rather than copied: `prompt::rebase_forward` is the one rebase-forward move, and the compaction and retarget landings differ only in the base they mint and the ref a decline marks. Every refusal precedes the mark (unknown workspace/agent/lineage, a grant the target config does not describe), a target already governing the agent is a clean no-op, and the mark is consumed in every outcome [bl-22a5]

- seed a new agent's working directory at creation: `lernie prompt --cwd <path>` and `lernie dispatch --cwd <path>` write the ARCH §3.3 working-directory mark — the same `refs/lernie/cwd/<agent-id>` the `cd` built-in writes and the executor reads at every tool spawn — once the agent's id has settled and before its first step, so a caller can put an agent to work in a checkout it owns. A second writer for one fact, not a second channel: the `cd` tool only exists once the agent is already running, and a caller cannot win the race to write the ref itself (the fork, the goal deposit and the driver launch are one move, so the id is learned only after step 1 may be underway). The directory runs `cd`'s own validation — exists, is a directory, survives the mark's trimmed-UTF-8 round trip — at the binding, before any branch, ref, worktree or inbox exists, and a git that cannot write the mark fails the creation rather than starting the agent somewhere else. Omission is unchanged behaviour (the worktree), and **nothing is inherited**: a child's mark is unset unless its own dispatch names one. The model-facing `dispatch` tool schema is deliberately unchanged [bl-d0b4]

- answer the three cold-start blind spots a first-run walkthrough hits: `lernie prime` now reports what it founded on stderr (both harness roots and what lives in each, plus this run's seed-if-absent split — `0 files seeded, N already present` is the re-run answer, not a second code path), stdout staying product-less per ARCH §3.4; a failed model call names the **provider row** it was routed under — lernie's fact, invisible to brazen, which can only say `<id>` — and a missing credential (brazen's `auth` kind) states the fix with that row substituted in (`bz --login --provider <row>`, its API-key env var, `bz --list-providers`); and the README's built-in-tool walkthrough shows what `lernie tool <name>` actually prints — the raw stdout/stderr/exit-code triple, not the ARCH §3.3 result envelope the harness composes from it — with `cd`'s "try it directly" replaced by the truth that it declines outside a step for the missing `LERNIE_CONV_REPO` [bl-7e9e]

- deflake the shared coverage gate: the driver-log poll in the ARCH §2.11 launcher tests reached its retry sleep only when the fire-and-forget child lost the race to the first read, so on a fast or lightly loaded box that line never executed and `make check` failed the 100% floor on a tree that had passed minutes earlier; the retry budget is now injected the way the sibling lock poll already does it, and a poll for a count the log can never reach exercises the retry and give-up arms on every box [bl-2625]

- the agent-name mint moves into lernie (yog bl-aca4 ruling): every creation path settles a name at its pre-flight — supplied → validated against the living agents, absent → a one-word name minted from the embedded EFF-derived wordlist against the same scan (RNG-start wraparound draw, bounded retry, loud exhaustion) — so no fork ends nameless, `lernie prompt`, `lernie dispatch` and the harness-initiated procedure dispatches included; the `dispatch` tool schema and skill teach `name` as an exposed parameter (what a name buys, that omission mints, that a supplied collision is refused; `required` stays `[role, goal]`); the crate exports the mint seam (`lernie::mint` — `mint`, the `Rng` trait, `SplitMix64`, `MintError`) so yog draws the same function through the crate for its preview and fire, the wordlist staying behind the function [bl-404d]

- settle the tool window a `lernie stop` fells, so a stopped agent stays restartable: the exiting executor commits one in-band `is_error` `tool_result` per unanswered `tool_use` id (the invocation was cut short) before it deposits its `stopped` epitaph, leaving a paired tail that warrants a model call — previously a stop taken inside a tool call left an unpaired tail, the next `lernie advance` declined with `UnpairedToolUse`, and every subsequent deposit was stranded with fork-from-history the only way out; the assistant's own reasoning is kept (the tail is settled, never deleted) and the model reads in band that it was interrupted [bl-b98d]

- capture a detached driver's stderr instead of discarding it: the ARCH §2.11 launcher now binds the child's stderr to `<workspace>/steps/<agent-id>/driver.log` (append-create, inherited across the ARCH §6 exec baton) rather than `/dev/null`, so the operator-facing lines a `setsid` driver has no terminal for — a compaction landing declined or superseded, a launch that failed into the accepted crash class, a budget stop — are on disk instead of nowhere; stdin and stdout stay null (a driver reads nothing and writes no product to stdout), the path is derived from arguments the launch already carries rather than configured, and a sink that cannot be opened declines the launch instead of silently falling back to null [bl-55f9]

- carry the ARCH §2.1 cross-document reference rule into the strings the binary prints: every section citation a user can see is now written `ARCH §N` rather than a bare `§N` — the adapter-missing and version-skew refusals, the config-commit control read, the reserved-model-id decline, the half-stream and unpaired-tool-use declines, the budget refusals and the budget stop, the workflow-action decline, the summary conflict-marker refusal, the governing-config declines, the launch and compaction-landing notices, the undescribed-tool refusal, the credential decline, the harness-root founding report, and the failed-branch advisory; `docs/USER_STORIES.md` US-24, US-06 and US-17 re-quote the corrected text, and the two half-qualified fork-point reasons (`ARCH §2.3, §7.2`) now qualify both halves. Rust doc comments are untouched — a bare `§N` there is still this repo's own ARCH, and no user reads them [bl-da57]

- apply the ARCH §2.1 cross-document reference rule to the two documents that number their own sections while citing ARCHITECTURE bare: every ARCHITECTURE reference in `docs/TAXONOMY.md` and `docs/USER_STORIES.md` now names its document (`ARCH §N`), each states the convention at its head, and a quotation keeps the quoted source's numbering (quoted spec prose and quoted program output are reproduced verbatim) — TAXONOMY's own §4 (*Tools, function calling, MCP*) no longer reads as the ARCH §4 it also cites; the four documents that number their own sections are now the four that comply, and the one remaining gap — the binary's own error strings, half of which cite `§N` bare — is filed as bl-da57 [bl-8766]

- close three doc-clarity hazards: cross-document section references now name their document (the rule is stated in ARCH §2.1 and applied across `docs/DESIGN_MCP_BRIDGE.md`, whose own §6 read identically to ARCH §6), the brazen citations name `specs/architecture.md` by path and quote the four sections lernie binds to, and the §2.1 bare-"call" ban gains an explicit programming-sense carve-out (call site, callback, callee, function call, system call) so the ban reads as what it always meant — no unqualified "call" for a model, tool, or API interaction [bl-1966]

## [0.0.6](https://github.com/mudbungie/lernie/compare/v0.0.5...v0.0.6) - 2026-08-02

### Changes

- address a terminating agent's result message by its epitaph: a **reply** (final response) answers whoever last prompted it — derived from the branch's own transcript, so an operator's question in a child's conversation is answered there and deposits nothing — while an **obituary** (stopped, budget-exhausted, died) still reports to the dispatcher; the §2.11 exit protocol now revives the recipient it deposited into, and the §2.6 work-product transfer and §6 delivered-child-result bindings apply only in the dispatcher's inbox [bl-a96a]

- teach the wait and the do-it-yourself default in the prompt surfaces: the worker soul and the `dispatch` skill now state that ending a step is how you wait (a deposit revives a quiescent agent, ARCH §2.11) and that sleeping or re-checking is a paid model call that learns nothing, and that the goal is yours to execute — dispatch buys separation or parallelism, and reporting that you dispatched is not answering a goal; the `message` and `bash` skills carry the same wait rule at their own point of temptation, and the `dispatch` skill is re-voiced out of the retired "subagent"/"conversation" vocabulary (its `handle` field is named as the child's address, not something to poll) [bl-93e6]

## [0.0.5](https://github.com/mudbungie/lernie/compare/v0.0.4...v0.0.5) - 2026-08-02

### Changes

- prune the fork point's dialog (`messages/**`, `summary/**`, `skills/**`) from every child's dispatch commit, so a child never opens on its dispatcher's conversation and cannot re-execute the parent's last user instruction (the yog bl-d023 spawn-a-subagent runaway); the compactor keeps the dialog it exists to compact, and fork-back-in roots keep the conversation they resume [bl-5a36]

## [0.0.4](https://github.com/mudbungie/lernie/compare/v0.0.3...v0.0.4) - 2026-08-02

### Changes

- apply_patch declines a symlink destination on Add, Update, and Move to — `symlink_metadata` on the final path, so a dangling link can no longer route bytes through to its target (Delete stays exempt: it removes the link itself) [bl-2502]

- match codex's blank-line grammar in apply_patch exactly: a bare blank line in an Add body or between sections declines loudly (write a lone `+` for blank content), blanks after `*** End of File` are ignored, and the Update-body empty-context reading is documented as faithful parity [bl-fdbb]

- exclude zero-run tasks from agent-eval's pass@1/pass@5 means instead of leaking `NaN%` into run and compare reports — unmeasured, not zero [bl-dad5]

- refuse a pinned document whose destination path crosses or lands on a symlink: `--pin` validation promised no traversal, and `write_into` now enforces it at write time too [bl-91f8]

- read the hold mark unconditionally in the tool-execution loop, so a hold whose control was since removed from config resumes cleanly instead of re-running committed blocks and double-depositing a `tool_result` [bl-11af]

- commit the provider's token usage with the model output it belongs to: a `messages/NNN-<model>.json` entry is now an API-shaped `{"content":[…],"usage":{…}}` object (the bare block array stays lawful and unmigrated), so a transcript reader states real token counts from the committed bytes alone [bl-718e]

- the hand-maintained changelog becomes the single authority: release-plz no longer writes CHANGELOG.md (`changelog_update = false`), the bl-1923 subject-protection preprocessor is deleted (release-plz preprocesses twice, so it doubled — 'fleet: fleet: drop …'), and `make promote-changelog VERSION=x.y.z` stamps [Unreleased] as the release section [bl-7558]

- record every result deposit at a durable `refs/lernie/returned/<child>` mark so `lernie scan` never fabricates a `died` epitaph for a compactor (or any child) whose return was consumed [bl-2c06]

- qualify the bare-'call' usages the 8/01-02 doc edits introduced, define tool window / grant gate / checkpoint origin, fix ARCH's rm cross-ref to §5.4, drop the cache-pin overload [bl-81ce]

- retire the compaction-merge story from PRINCIPLES, USER_STORIES, README, and the ARCH shipped-state notes: rebase-forward is the landing, nothing merges [bl-10a2]

- back-fill the 24 missing [Unreleased] bullets for the v0.0.3..main deliveries [bl-0b1f]

- partial compaction with rebase-forward: zero-downtime compression of a commit span [bl-bc9c]

- connection points in the tool-call path: a gate seam, and controls shipped as knobs [bl-de6d]

- design the MCP client bridge as an external tool: one adapter binary opens the integration ecosystem (docs/DESIGN_MCP_BRIDGE.md) [bl-3c76]

- retire the global models table: `install/models.yaml` ships mechanism only (the optional `adapter:` override — no model ids, capabilities, or context windows in git), a role's `providers.yaml` assignment is the whole model binding, and the roles-against-models cross-check is deleted; a leftover `models:` block in an operator's file parses as inert [bl-35e2]

- a multi-tool tool: structured tool calls as arguments, with execution metadata [bl-8ee7]

- an apply_patch-class edit tool: atomic multi-file patch with fuzzy context matching [bl-ae6b]

- caller-supplied pinned documents reach prompt and dispatch [bl-fb5c]

- agent-eval reports quality, wall time, attempts, tools, and usage [bl-36fa]

- assembler read path trusts composed bytes: refuse a composed entry carrying literal conflict-marker lines [bl-c867]

- bound tool output committed to the transcript: head+tail cap with an honest truncation marker [bl-d5fa]

- protect leading 'word:' subjects from release-plz's conventional-commit parser, which rendered 'e2e::advance_cli …' as ':advance_cli …' in the 0.0.2 changelog [bl-1923]

- give the compactor a read tool and compose the summaries and work products its manifest entry names [bl-2c63]

- the agent's name reaches the model through the assembled context, not as prose prepended to the first user message [bl-d55f]

- correct ARCH §5.1's worktree invariant: the manifest IS the inclusion filter, and a worktree file no role names composes into nothing [bl-b415]

- every tool result now carries a result envelope — the exit code stated on its first line, stdout, then stderr under a `--- stderr ---` marker whenever the tool wrote any, on success as well as failure; a model can tell exit 1 from 127 from 143, and a warning from a command that exited 0 is no longer dropped [bl-ffc5]

- fork-from-history and config-branch selection reach the CLI: --from <ref> on prompt/dispatch, --config <name> on prompt [bl-a693]

- guard the seeded `models.yaml`/`providers.yaml` provider names against brazen's actual resolved table in CI, so a shipped row brazen can't serve fails a test instead of an operator's first dispatch [bl-9391]

- agent naming becomes a first-class fact: --name at prompt/dispatch, stored under the agent; message resolves id-or-unique-name [bl-c8ed]

- agents get a cd tool: a builtin that changes the agent's own working directory for all subsequent tool calls [bl-a501]

- lernie delete <workspace> <agent> [--children]: agents gain a lawful removal verb [bl-0d9e]

- clarify the bash tool spec for models — local, non-interactive, worktree-rooted, stateless between tool calls — aligned with codex's shell tool [bl-298c]

- extract fleet/ to ~/ops/fleet: the demo is a consumer artifact and does not belong in the harness repo; README keeps a pointer [bl-b892]

- fleet: drop the bl-a900 grant-union workaround, update README/comments for the five landed fixes, re-run the live e2e green [bl-e5aa]

- a child role's tool grant is no longer silently capped by its dispatcher's: the fork prune reads the child's own grant, so a granted tool with no descriptor in the parent's tree still reaches the child's request [bl-a900]

- model-tool dispatch no longer forks the child between the parent's tool_use commit and its tool_result commit, so a child cannot inherit a dangling tool_use [bl-4231]

- declared-is-not-callable now holds for every role: tool_step::run_tool_calls refuses any tool outside the caller's grant, not just the compactor's [bl-5a1f]

- validate pooled skill frontmatter at prime/new/config snapshot time, so a malformed SKILL.md cannot poison existing workspaces [bl-e3f5]

- work-product transfer no longer deletes the parent's descriptions/**: transfer.rs CONTEXT_EXCLUDES carries 'descriptions' [bl-475a]

- fleet: role-separated agent fleet (coordinator/shepherd/sensor/builder/steward) demo on lernie — souls, role grants, mock slack tool triples, live e2e test [bl-7780]

## [0.0.3](https://github.com/mudbungie/lernie/compare/v0.0.2...v0.0.3) - 2026-07-30

### Changes

- lernie's brazen pin is =0.0.4 while crates.io has 0.0.5: releasing 0.0.3 as-is locks the skew into yog's dependency graph [bl-e4ef]

- agent worktrees carry descriptors for tools the role cannot call: descriptions/** is snapshotted and inherited unfiltered by the grant [bl-18a9]

- runaway recursive compaction dispatch: compactor branches re-trip every_n_commits, max_depth is unenforced at dispatch, and a conflicted compaction merge commits its markers [bl-a9eb]

- shipped template grants the worker role only [bash, read_file, load_skill] — no root agent can message a sibling or dispatch a child out of the box [bl-38c2]

## [0.0.2](https://github.com/mudbungie/lernie/compare/v0.0.1...v0.0.2) - 2026-07-27

### Changes

- Resolve the release-binaries tag from the pinned push sha rather than a
  main-racing `git describe` [bl-8f7c] *(bullet restored 2026-08-15: the
  delivery predates the changelog guard's window and had none)*
- Lost wakeup in the 2.11 deposit-probe-launch protocol: a deposit racing a driver's last inbox read is stranded forever [bl-9c8f]

- record the 2026-07-27 live walk — upgrade live-verified items from unit-only/unchecked, note the two non-findings [bl-be70]

- lernie dispatch skips the shared id/workspace guard: raw git argv on a missing workspace, config-derivation voice on a missing agent, raw sha on an unknown role [bl-c89b]

- lernie config editor-failure decline names neither the $EDITOR value tried nor the fix [bl-79ea]

- lernie config --from <nonexistent> dumps the raw git argv and the internal .config-author path instead of naming the missing lineage [bl-55e0]

- The built-in tool set is undiscoverable from the CLI: 'lernie tool --help' shows a bare <NAME> and the unknown-tool decline lists nothing, while load_skill's sibling decline names its whole pool [bl-4bd1]

- lernie new pointed at an existing FILE says 'I/O error: Not a directory (os error 20)' — the destination guard covers non-empty dirs but not non-dirs [bl-8efa]

- README does not document the opt-in commit-identity guard shipped in tests/commit_hygiene.rs [bl-303d]

- commit-identity guard test + changelog normalization [bl-3ac2]

- lernie scan aborts the entire pass with a raw git error when any agents/* branch's derived parent has no ref (filed upstream as 'exit 1 for a root with pending mail' — that repro is exit 0) [bl-025b]

- e2e::advance_cli baton test outruns its 120s evidence-poll bound when the box runs several full suites at once [bl-2bf0]

- 0.0.1 ships two binary distribution channels (crates.io, GitHub release tarball) that the README documents no path for: no cargo install line, no bz step, and the tarball carries no docs at all [bl-33ef]

- A missing bz surfaces as 'adapter subprocess: No such file or directory (os error 2)' — the one error every binary-install user hits names neither bz nor the fix [bl-63c1]

- lernie advance on a nonexistent agent exits 0 silently AND mkdirs an orphan inbox — the id-existence guard is missing at exactly the verb README says has it [bl-bbba]

- README release-chain sentence describes the pre-bl-a124 containment: 'bl close reaches GitHub, which runs CI, which runs release-plz' is now inverted [bl-19d5]

- parent_revival and sweep_deposits_died flake under load (post bl-6987 sweep) [bl-7318]

- print the linked brazen pin in lernie --version (e.g. "lernie 0.0.1 (brazen 0.0.4)") [bl-c1b9]

## [0.0.1](https://github.com/mudbungie/lernie/compare/v0.0.0...v0.0.1) - 2026-07-26

### Changes

- Derive experiments/baseline/workflow.yaml from template/workflow.yaml instead of copying it [bl-aa9a]

- Scope stop-cascade pgid discovery so it cannot signal the wrong process group [bl-5f0c]

- Add integration coverage for stop --stop-children [bl-3761]

- Bump the brazen pin to =0.0.4 [bl-8c92]

- Package for crates.io: metadata, repo-development excludes, eval-island resolution [bl-8801]

- Resolve a repo-local pinned bz for tests so parallel agents' installs cannot race [bl-8366]

- Implement the spawn_root_agent action the template workflow declares [bl-0e79]

- Fix doc and terminology drift: session POSIX carve-out, README drift, test-double renames [bl-81a0]

- Subtract the inert drop_oldest_steps overflow policy [bl-7846]

- Exit clean on lernie stop during a model call, per the §2.9 contract [bl-5156]

- Deflake spawn_retries_past_transient_etxtbsy, which raced two wall clocks under load [bl-7a3f]

- Install bz in ci.yml so the real-bz e2e tests run on GitHub CI [bl-636b]

- Capture adapter stderr so startup failures no longer masquerade as killed-mid-stream [bl-cd6b]

- Run tests/install.rs in the close gate, outside tarpaulin [bl-f01f]

- Rewrite the README compaction and dispatch narrative off deleted code [bl-a227]

- Keep the compactor's private transcript out of the parent on compaction merge [bl-4fdf]

- Report the real size on read_file oversize, and stop lernie new silently dropping descriptions/ on an unseeded data root [bl-71b8]

- Tear down the transient checkout when a lernie config authoring pass is declined or fails [bl-54aa]

- Preserve a config/* ref through replay so a replayed workspace can be driven [bl-aabb]

- Author docs/USER_STORIES.md, the promise suite 0.0.1 is evaluated against [bl-0135]

- Wire summarize at assembly to trigger the §6 compaction checkpoint [bl-a1a1]

- Switch crates.io publishing to trusted publishing (OIDC) and drop CARGO_REGISTRY_TOKEN [bl-6cfb]

- Strengthen command_surface_parity.rs to argument- and product-level bijection [bl-4762]

- Validate the agent id at the inbox boundary so lernie message errors on a nonexistent agent [bl-bdc7]

- Compose a standalone skill's frontmatter into description-always [bl-ae66]

- Run bash and tool subprocesses in the agent's worktree, not the operator's cwd [bl-2503]

- Launch the parent's driver on child terminal deposit, so revival needs no manual scan [bl-4a6c]

- Fix the coverage-measurement flake: an intermittent one-line miss from llvm region attribution [bl-1c2e]

- Inject the adapter target through Fx, and publish to crates.io [bl-612a]

- Bump the brazen pin to =0.0.3 [bl-143e]

- Correct the release-plz.yml header comment: four jobs, including prune-release-branches [bl-6b52]

- Prune superseded release-plz-* branches in release-plz.yml [bl-2e35]

- Add build-gated release-plz release automation [bl-2e8d]

- Add the live-wire smoke test, the first real model call (make smoke) [bl-06d5]

- Split child_result.rs back under the 300-line code cap [bl-19cb]

- Give the Terminal(Epitaph) and AdvanceHandoff::Done payloads a runtime reader [bl-4f6d]

- Wire manifest.yaml into §5.2 context assembly [bl-e0cb]

- Seed lernie new control files from the config-root template/ override, with the embedded fallback [bl-e795]

- Unify the §3.3 tool-resolver third hop with the injected driver target [bl-eb98]

- Wire the config machinery — manifest, version, loaders, schema generation — into the verbs [bl-9e2d]

- Update the README GUI pointer: the sibling repo is now yog, not lernie-ui-egui [bl-60f7]

- Expose the command surface as a library for exact-pin consumers, and parametrize the driver/successor exec target [bl-231c]

- Add lernie prime: idempotently found the installation substrate (config root plus data root), honoring LERNIE_HOME [bl-6d83]

- Open the dispatch role set so lernie dispatch <role> accepts any config-defined role [bl-f72b]

- Define the nature of a role: what it is, what it binds, where it lives [bl-3a85]

- Land the workspace substrate: config branches, agents/* refs, no main (§2.2–§2.3 physical) [bl-a51c]

- Correct the invalid worker-default model id that no mocked call could catch [bl-3157]

- Clear repo-wide rustfmt drift and pin the toolchain [bl-f830]

- Land the evaluation layer: task suite, agent-eval, bundle/replay (§9, v0.9–v0.10) [bl-8094]

- Decouple the GUI: extract lernie-ui-egui to its own repo and strip the crate plus tethers from lernie [bl-bdd2]

- Derive BRAZEN_PIN from Cargo.toml, the pin's single home [bl-51ef]

- Set the root version to 0.0.1 for the first crates.io release [bl-58a8]

- Tidy publish hygiene: publish=false on lernie-ui-egui, repository field on the root [bl-a908]

- Complete workflow actions v0.7 (following bl-6a3b): the remaining executors and the verifier gate end-to-end [bl-bd8a]

- Wire the compaction bindings live: dispatch(compactor) on checkpoint, compaction_merge on return, role-aware advance [bl-2d5a]

- Add agent-eval --config/--suite/--runs (v0.10) [bl-25fc]

- Land real compaction: model-driven compactor, checkpoint triggers, the compaction merge (§2.6–§2.7) [bl-9dbd]

- Land workflow actions: event-to-action bindings act at runtime (§6, v0.7) [bl-6a3b]

- Land the child step loop: dispatched children run to terminal and deposit (§2.5 live) [bl-c33b]

- Add skill body-on-demand: agent-elected skill load into the worktree (§3.3) [bl-4af9]

- Document the exec baton as structural state-safety (§6, §3.1, PRINCIPLES) [bl-0855]

- Add the config-commit authoring verb: harness-assisted config edits beyond lernie new [bl-2774]

- Add the §7.1 workspace view and the §3.5 agent-state classification [bl-46b4]

- Add lernie advance, the driver verb: exec baton, lease handoff, launch detachment [bl-4684]

- Wire SIGTERM to the run_tool_calls stop flag so stop during tool execution exits on a clean stopped deposit [bl-f2a8]

- Segment scan into driver, reviver, and janitor so crash-rate events do not run at step frequency [bl-5846]

- Add the agent-level stop cascade: --stop-children walks the id namespace, kernel pgid scoped to one executor [bl-535d]

- Discover the executor pid via the lock fd rather than response.json in lernie stop [bl-aafc]

- Re-voice the §3 process model and note NFS as an unsupported configuration [bl-8122]

- Deposit the stopped epitaph from the SIGTERM handler [bl-9f53]

- Add the startup scan: silent-death sweep deposits and inbox flush [bl-d148]

- Delete merge/: the result-message return replaces rebase-then-merge-back [bl-4ce8]

- Rename the assistant origin token so the model id authors the entry [bl-79aa]

- Add the delivery drain: step-boundary inbox drain and delivery commits [bl-1129]

- Re-point the context assembler at the transcript, and delete the accumulator and output.json read path [bl-26cb]

- Add the inbox substrate: executor flock, deposit, the lernie message verb, the message tool [bl-cb44]

- Add the transcript writer: stream assistant output to staged transcript entries [bl-4798]

- Design the §2.11 inbox substrate: deposit, delivery, executor lock [bl-4298]

- Design the §2.3 transcript writer: context has one home [bl-a847]

- Delete await_tool: await and check have no referent once step 5 is total [bl-2ca1]

- Dissolve await: every terminal event deposits a result message [bl-65d8]

- Wire the descriptions-always producer to populate descriptions/{tools,skills}/ at conversation-repo creation [bl-3092]

- Design the workspace substrate: one repo, config branches, agents as worktrees, merge-back eliminated [bl-b09c]

- Give context one home: committed transcript, no in-RAM history, append-only assembly [bl-c904]

- Split the harness root along XDG lines into config and data dirs, with LERNIE_HOME collapsing both [bl-c6e7]

- Adopt terminology ladder v2 — workspace, config, agent — with exchange demoted to a span [bl-08df]

- Collapse §6 budgets to one live whole-tree check and delete clamped inheritance [bl-f48c]

- Settle message delivery versus blocking await for reminder-shaped children (§2.5, §2.11) [bl-2ff2]

- Compose role tools into the model call by loading descriptions/tools/*.json into CanonicalRequest.tools [bl-9e96]

- Record messaging as a deferred lateral prompt-injection surface (§11) [bl-962d]

- Add per-conversation budgets: workflow.yaml max_total_tokens/max_wall_seconds/max_depth, spend derived from disk, checked at the step boundary (§6, v0.7) [bl-9e9b]

- Amend §2.11 for writer and driver totality [bl-3eea]

- Scrub the inherited git env from tests/prompt_retry.rs, and correct stale providers.yaml references in per_repo_providers.rs [bl-4a9b]

- Swap the data plane to brazen bz: exec per attempt, harness-owned retry, config fold, delete lernie-provider-anthropic (§4.4, §2.10, §3.5, §4.1–§4.3) [bl-56ee]

- Design front-door messaging (§2.11): the queue model [bl-ed40]

- Add the additive brazen read-side transition: src/provider/segment.rs classifies a closed response.json per §4.4, with the dual-vocabulary seam isolated in one function [bl-507a]

- Author ARCHITECTURE §3.6, "Sandboxed tools (v1.1)" [bl-0bae]

- Resolve six attempt-segment spec holes in docs/ARCHITECTURE.md [bl-5811]

- Author ARCHITECTURE draft v0.4, the harness-repo fold: brazen is the provider layer, and §4 is rewritten around the bz pipe contract [bl-f739]

- Add the make ui REPO=<path> target [bl-4d80]

- Detect kill-mid-stream subagents via a /proc fd scan [bl-c9ec]

- Add the UI new-prompt and stop buttons via cli_outbound (v0.5 P11) [bl-163d]

- Add lernie stop: cascading SIGTERM to the executor's process group, pid discovered by /proc fd scan (§2.9, v0.5 P10) [bl-a144]

- Resolve dispatch handles from the await built-in (v0.4 P3) [bl-829f]

- Amend ARCHITECTURE and PRINCIPLES to excise user-action resume in favor of lernie advance [bl-abf3]

- Spawn subagents from the dispatch built-in via the §3.4 CLI (v0.4 P2) [bl-175a]

- Generalize the lernie dispatch CLI for arbitrary roles (v0.4 P1) [bl-88f4]

- Add derived branch-state indicators (in_flight, stopped) to the UI, and amend §2.9 to drop the cancel marker [bl-de6b]

- Pin tarpaulin 0.35.2 to stop a silent coverage-denominator shrink [bl-ae88]

- Bump actions/checkout to v6 and actions/cache to v5 [bl-3db1]

- Stream response.json as JSONL with writer-closes-fd completion (v0.3.1 P3) [bl-584d]

- Configure the git identity on the CI runner [bl-8f56]

- Add the llvm-tools-preview component for tarpaulin [bl-45e7]

- Relocate the harness step record and simplify the snapshot (v0.3.1 P2) [bl-10dd]

- Amend ARCHITECTURE to move step records out of the worktree (v0.3.1 P1) [bl-4117]

- Add a GitHub Actions CI workflow running make ci [bl-e99b]

- Split the user quickstart from the contributor setup [bl-b8ec]

- Add the bash built-in tool (v0.3) [bl-ecf1]

- Scaffold the harness root from make install (phase 7) [bl-66da]

- Add the read_file built-in tool (v0.3) [bl-a96a]

- Add the multi-step exchange loop (v0.3) [bl-9221]

- Update the UI fs_watcher prefixes and git_tree renderer to the v0.3 shape [bl-3465]

- Add the tool executor: SpawnTool plus a per-call disk record (v0.3) [bl-7c2a]

- Regenerate the schemas and sweep the last strings (phase 6) [bl-d135]

- Write compactor output to summary/<NNN>.md under merge=ours discipline (phase 5) [bl-d944]

- Add the tool_use and tool_result wire types plus the tools request field (v0.3) [bl-8be5]

- Add the soul and role machinery, and retire agents.yaml (phase 4) [bl-70b9]

- Pin the v0.3 tool contract in ARCH §3.2, §3.3, §4.3, §11, §12 [bl-fdb9]

- Migrate the prompt path to v0.3 (phase 3) [bl-7bca]

- Add the adapter streaming wire (§4.4) [bl-de80]

- Add the v0.3 conversation-repo template and scaffold (phase 2) [bl-ecda]

- Add the harness root and split global from per-repo providers (phase 1) [bl-d7b1]

- Redesign the conversation-repo layout and retire invocation as a structural term [bl-32ab]

- Add Regenerability to ARCHITECTURE and PRINCIPLES, and name the workflow interpreter [bl-cb63]

- Add harness-neutral adapter-wire types in src/provider/wire.rs [bl-bf79]

- Extract lernie-provider-anthropic to its own workspace crate [bl-f8bd]

- Add a --request <path> file-input flag to lernie-provider-anthropic (§4.4) [bl-becc]

- Pin the §4.4 non-streaming response shape to the Anthropic wire pass-through, with parser tests on the required fields [bl-2c54]

- Add a git-tree renderer for v0.2-shape repos [bl-8af1]

- Add the terminal compaction stub and the no-ff merge back [bl-8c66]

- Add a git-tree renderer for v0.1-shape repos [bl-209e]

- Scrub the branches.json nonexistence checks [bl-574a]

- Add the CLI outbound module, which execs a lernie subcommand [bl-02da]

- Add the filesystem watcher module (inotify with a polling fallback) [bl-ea1d]

- Retire branches.json for the single-source-of-truth principle [bl-4652]

- Add the lernie-ui-egui skeleton: workspace plus placeholder binary [bl-1013]

- Track unmerged branches in branches.json [bl-a764]

- Spawn the exchange branch with step commits [bl-e7e1]

- Define the harness and UI roles and the filesystem-as-event-stream contract [bl-bcd9]

- Retire the --endpoint argv for describe-driven endpoint discovery [bl-effb]

- Copy binaries to ~/.local/bin from the install target [bl-b64e]

- Add the lernie prompt subcommand: one committed exchange per invocation [bl-e048]

- Add the "everyone uses the front door" principle and §3.4, CLI as control plane [bl-dfb7]

- Extract the Anthropic adapter as the lernie-provider-anthropic binary [bl-7cfa]

- Define the provider-adapter contract and externalize the provider layer [bl-415c]

- Rewrite disk-first and symlink CLAUDE.md to AGENTS.md [bl-621d]

- Add the Anthropic Messages API client (blocking, non-streaming) [bl-9600]

- Add the lernie binary with a new subcommand for conversation scaffolding [bl-2904]

- Scaffold the conversation repo under template/ [bl-c91c]

- Promote "disk first" to the lead principle and fold in the bus framing [bl-4d73]

- Load and validate manifest, workflow, providers, agents, and version [bl-5bbc]

- Add the MIT LICENSE, the Cargo.toml license field, and a README note [bl-ffb8]

- Tighten the architecture spec: streaming, compaction, hooks, retry, principles [bl-2736]

- Revise the branch topology: dispatches branch, steps commit [bl-32fd]

- Align ARCHITECTURE.md to TAXONOMY.md terms [bl-cd2b]

- Add the Rust crate with a Makefile and pre-commit hook [bl-fe61]

- Add the .gitignore

- Initialize the repository
