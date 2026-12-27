# Roadmap

Ordered; the PM allocates versions and merges.

| # | Row | State |
|---|-----|-------|
| 1 | Setup: lane docs, CI/protection/licence/tag state report. | done (#2) |
| 2 | Issue #1 "Workspace not initialized": fix the LSP handshake, regression test against real rust-analyzer. | done (#3) |
| 3 | Current: newest crates.io deps, MCP protocol version, edition/MSRV, hosted CI (fmt, clippy, test, doc, deny, audit). | done (#4) |
| 4 | Decide with evidence: publish to crates.io (at minimum claim the name). | done: 0.1.11 published; later versions not published |
| 5 | Patent sweep (`C:\Projects\PATENT-SWEEP-PROCESS.md`) before any release. | done for 0.1.4 and 0.2.x; recurs per release |
| 6 | Split `src/main.rs` into modules, no behaviour change. | done (#5) |
| 7 | MCP spec 2026-07-28 migration (stateless, per-request version in `_meta`, `server/discover`). | done (#10) |
| 8 | Replace the unmaintained tower-lsp. | done (#9): `lsp-types` + `url` with our own client |
| 9 | Issue #12: `get_diagnostics` returns `[]` for `main.rs` beside `lib.rs`. | done (#18): Cargo behaviour, documented |
| 10 | Replace the own MCP protocol layer with MCPAnt 0.1.0 (mcpant roadmap row 3a). | done (#20) |
