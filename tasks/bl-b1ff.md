+++
title = "compaction is a commit clock: twenty turns of 'hi' compact a conversation holding a few thousand tokens — add a prompt_tokens trigger and ship it as the default"
created = 1796876901
updated = 1796876903
claimant = "Swam"
priority = 2
root_commit = "12899370c9ec7a5ed7f8e26d3d4fb914ea6c3310"
tags = ["bug"]
+++
Operator ruling 2026-12-09: the compaction schedule should be tunable but based on the amount of context; 'nearly full' is the operator's to decide; a hundred turns of trivial chat must not compact. Observed: the shipped template's every_n_commits n:20 compacted a conversation at under 13k prompt tokens four minutes in, folding away the operator's just-sent message. Overrules the §5.1/§5.2 refusals (bl-4c64, bl-d21b) to flip the default. Plan: new trigger prompt_tokens (due when the last usage's prompt side reaches n tokens, no window needed, never declines); template default prompt_tokens n:150000; window_percent stays the percent spelling for rows that state a window; docs amended.