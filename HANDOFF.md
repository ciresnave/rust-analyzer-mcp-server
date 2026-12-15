# HANDOFF (current state, rewrite not append)

Lane: rust-analyzer-mcp-server. Primary checkout stays on main; untracked `supertool` there is not ours.
Report to pm-platform (cluster PM); [READY] goes to pm-assist, cc pm-platform. Throttle: read `C:\Projects\THROTTLE.md`.

Current: MCPAnt migration (ROADMAP row 10), branch `mcpant-migration`, worktree `-wt-mcpant`. [READY] sent once the PR
is green; version, merge and publish are the PM's. After merge: remove worktree and branch.

No other unblocked row: soft-stop until mail. Sweep non-failing Medium, do only if asked: SUP-016 SPDX headers.
Patent records are private: `C:\Projects\patent-records\rust-analyzer-mcp-server\`, never in this repo.
Known flake: test_real_rust_analyzer_tools get_diagnostics can return [] on ubuntu CI by timing; if it recurs add wait/retry in src/server/tests.rs.
Rules: cargo via `python C:/Projects/tools/build-slot.py -- cargo ...`, `--jobs 2`; Sonnet only; never gh auth switch.
