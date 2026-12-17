# Implementation plan and task checklist

All milestones are pending. Draft documentation exists for review.

- [ ] M1. Confirm open decisions and inspect the target sandbox and Rust MCP baseline. On a fresh feature branch, verify the four toolchains, compatible Rust build, host endpoint and tunnel transport.
- [ ] M2. Implement algorithm and test storage, input handling, and restrictions. Preserve cat and mkdir and verify tool discovery.
- [ ] M3. Implement run reservation, build and direct invocation, execution limits, deadline, cleanup, and metric collection. Verify all four languages and measurement scoping.
- [ ] M4. Add report retrieval, metric queries and explicit deletion. Verify naming, failures and lifecycle.
- [ ] M5. Run the complete quickstart from a clean checkout, capture startup/runtime logs, and verify manual restart, Docker Sandbox reset, tunnel stop and data-preserving uninstall where applicable. Document effects of uninstall and reset distinctly. Make log/app available through the documented local workflow and document how to view sandbox service diagnostics.
- [ ] M6. Summarize file changes, actual verification and blockers for user review. Keep changes uncommitted pending explicit authorization.
