# ADR 001 — Sandbox, transport and report lifetime

Status: User-selected direction. Implementation details pending owner review and sandbox verification.

Keep one Docker Sandbox for the lab. Build the Rust MCP inside it using preinstalled toolchains. Expose its endpoint to the host and route ChatGPT access via the host's Secure MCP Tunnel. Keep MCP startup manual.

Reports identify individual runs with UTC timestamps. Their lifetime is independent of the related algorithm and test. They can be explicitly deleted within a session, and restarting either MCP or Docker Sandbox ends the session, terminates all workloads and clears all agent-generated files.

Measure sandbox resources at baseline and during execution. Record attributed algorithm-tree disk bytes alongside backing disk activity. Surface unavailable measurements with their reason.
