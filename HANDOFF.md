# HANDOFF (current state, rewrite not append)

Lane: rust-analyzer-mcp-server. Primary checkout stays on main; untracked `supertool` there is not ours.
Report to pm-platform (cluster PM); [READY] goes to pm-assist, cc pm-platform. Throttle: read `C:\Projects\THROTTLE.md`.

Current: pm-platform TASK "patent-sweep-for-0.2.x" (publish waits on it; stop before publish). Done on branch
`lane/patent-sweep-02` (worktree `-wt-patent`), one PR. After it merges: delete branch and worktree.
Check: `gh pr list --head lane/patent-sweep-02 --state all`.
Publish/tag is the PM's.

No other unblocked row: soft-stop until mail. Sweep non-failing Medium, do only if asked: SUP-016 SPDX headers.
Patent watch: US20250231801A1 claim 19 arguable/low (still pending 2026-12-08).
Known flake: test_real_rust_analyzer_tools get_diagnostics can return [] on ubuntu CI by timing; if it recurs add wait/retry in src/server/tests.rs.
MCPAnt: moving this server onto rmcp = separate PM row: DO NOT START.
Rules: CARGO_BUILD_JOBS=2, one build at a time; Sonnet only; never gh auth switch; never `git checkout <file>` over uncommitted work.
