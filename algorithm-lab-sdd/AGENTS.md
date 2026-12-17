# Agent instructions

Work in Nicolas-C-G/algorith-lab. Use a fresh feature branch for each feature. Never commit directly to main. Every commit requires explicit user authorization. Do not push unpublished work unless authorized. Do not add these drafts to a commit implicitly.

Use Rust-utilities/MCP on main as the baseline for the Rust MCP SDK, cat/mkdir behavior, and smoke-test patterns. Preserve their restricted data-root semantics. Inspect actual checkout instructions and report any integration mismatch.

Read docs/REQUIREMENTS.md, docs/OPEN-DECISIONS.md, and the feature specs before editing. Ask the owner before implementing any unconfirmed externally visible behavior. Write, build, and test the implementation inside Docker Sandbox.

Keep generated data and logs out of Git. Add tests for new behavior and keep source comments focused on resource accounting, lifecycle boundaries, and concurrency invariants. Document verified install, build, launch, test, logs, stop, and uninstall commands. Maintain docs/PLANS.md with actual evidence and blockers.
