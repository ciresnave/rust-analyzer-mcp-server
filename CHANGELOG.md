# Changelog

## Unreleased (not breaking)

- Fix: `get_diagnostics` waits for `cargo check` to finish. With rust-analyzer 1.101.0 it could return only rust-analyzer's own diagnostics, without the compiler's errors and warnings.
- CI: `actions/checkout` v7.0.1.

## 0.3.3 - 2026-12-25 (allocated by pm-assist; dependency updates, behaviour unchanged, not breaking)

- Dependencies at their newest releases: `mcpant` 0.1.0 to 0.2.0 (the server's tool handlers adapt to its new reply type; tool behaviour is unchanged), `notify` 9.0.1 and `tokio` 1.55.

## 0.3.2 - 2026-12-17 (allocated by pm-assist; CI only; not breaking)

- CI: the `deny` job's cargo-deny action is repinned to the composite action's fixed defaults (`--all-features`, the Docker action's argument order).

## 0.3.1 - 2026-12-17 (allocated by pm-assist)

- CI: the `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (no Docker Hub pull).

## 0.3.0 - 2026-12-15 (allocated by pm-assist; **BREAKING**: tool results and errors are JSON)

- The MCP protocol layer is now [MCPAnt](https://crates.io/crates/mcpant) 0.1.0 over `rmcp`, replacing this server's own. Protocol revisions 2024-11-05 to 2025-11-25 and 2026-07-28 are still served.
- Breaking: tool results are JSON text. `get_diagnostics` returns `{"file", "diagnostics"}`, the position tools return `{"hover" | "definition" | "references" | "completions": ...}` and `analyze_workspace` returns `{"analyzed_files": n}`, in place of prose.
- Breaking: a failed tool call returns `{"error": {"code", "message"}}` with `isError`; `code` is `bad_request`, `tool_failed` or `unknown_tool`. An unknown tool was a JSON-RPC error before.
- Unknown methods now answer JSON-RPC -32601 (was -32603). A client on a revision older than 2026-07-28 must send `initialize` before other requests.
- Replies still pending when the client closes stdin are dropped: keep stdin open until they arrive.
- CI: CodeRipper portfolio checks repinned (CodeRipper 0.48.27).
- Dependencies: lock file refreshed (serde 1.0.230 replaces the yanked 1.0.229, tokio 1.54.2, mio, socket2).

## 0.2.3 - 2026-12-09 (allocated by pm-assist)

- Docs: patent sweep for the 0.2.x line; ROADMAP updated. No code change.

## 0.2.2 - 2026-12-09 (allocated by pm-assist)

- Docs: corrects the #12 note. `get_diagnostics` returns `[]` for `main.rs` while `lib.rs` fails to compile because Cargo does not check the binary; it is not a same-name-target or rust-analyzer fault. README credits `lsp-types` instead of the removed `tower-lsp`.

## 0.2.1 - 2026-12-07 (allocated by pm-assist)

- CI: advisory CodeRipper portfolio checks on every pull request.

## 0.2.0 - 2026-12-07 (allocated by pm-assist; **Breaking**)

- Security: serde_json 1.0.154 -> 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).
- Dependencies: notify 8 -> 9, anyhow 1.0.105, lock file refreshed (clears the yanked pin-project-lite 0.2.17 and the rustix advisory RUSTSEC-2026-0486); unused dev-dependency tokio-test removed.
- Breaking for source builds: the minimum Rust version is now 1.91 (was 1.85.1).

## 0.1.13 - 2026-11-24 (allocated by pm-assist)

- Docs and lock only: README note for #12; `url` 2.5.9 in Cargo.lock (RUSTSEC-2026-0592).

## 0.1.12 - 2026-11-22 (allocated by pm-assist)

- Fixes: a failure inside a known tool is now an MCP tool-execution error (`isError` result the model can read), not a JSON-RPC protocol error; an unknown tool is still a protocol error. Tests added.
- Docs: README gains a `cargo install rust-analyzer-mcp-server` section (0.1.11 or later).

## 0.1.11 - 2026-11-21

- Fixes: `analyze_workspace` deadlock; `get_diagnostics` resync no longer loses diagnostics; no empty result before the 5s grace. Test `test_real_rust_analyzer_tools` (real rust-analyzer). Allocated by pm-assist.

## 0.1.10 - 2026-11-20

- Adds the documented `RUST_ANALYZER_PATH` override for the rust-analyzer binary; README no longer claims `RUST_LOG` (it was never read by the code).

## 0.1.9 - 2026-11-16

- dependencies: bytes 1.10.1 -> 1.12.1 (dependabot #6).
