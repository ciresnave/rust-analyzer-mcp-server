# HANDOFF (current state, rewrite not append)

Lane: rust-analyzer-mcp-server. Primary checkout stays on main; untracked `supertool` there is not ours.
Report to pm-platform (cluster PM); [READY] goes to pm-assist, cc pm-platform. Throttle: read `C:\Projects\THROTTLE.md`.

Current: one PR from `lane/issue-12-roadmap` (worktree `-wt-i12`): #12 correction + ROADMAP state column. After it merges:
delete branch and worktree, confirm #12 closed. Check it with `gh pr list --head lane/issue-12-roadmap --state all`.
Publish/tag is the PM's: crates.io and the last tag are 0.1.11, behind main (serde_json >=1.0.157 is only on main).

No other unblocked row: soft-stop until mail. Sweep (0.48.1) non-failing Mediums, do only if asked: SUP-016 SPDX headers,
WSP-013 docs/PATENT-SWEEP.md (no 0.2 version; one unread hit at line 86). Patent: US20250231801A1 claim 19 arguable/low/watch.
Known flake: test_real_rust_analyzer_tools get_diagnostics can return [] on ubuntu CI by timing; if it recurs add wait/retry in src/server/tests.rs.
MCPAnt: moving this server onto rmcp = separate PM row: DO NOT START.
Rules: CARGO_BUILD_JOBS=2, one build at a time; Sonnet only; never gh auth switch; never `git checkout <file>` over uncommitted work.
