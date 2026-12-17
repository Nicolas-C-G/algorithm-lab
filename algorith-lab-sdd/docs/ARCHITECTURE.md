# Architecture

ChatGPT connects through Secure MCP Tunnel on the Ubuntu host. The tunnel targets the host-visible MCP URL. The Rust MCP HTTP endpoint lives inside the Docker Sandbox. Use the existing Rust MCP as a source-code baseline and verify the URL transport through the tunnel adapter. The existing server uses stdio, so the URL entry point requires explicit integration testing.

The MCP service owns record validation, report identity and lifecycle, and tool responses. The runner prepares a dedicated job directory, compiles when required, and directly launches the program with one data file path. The collector captures sandbox metrics and algorithm process-tree I/O. The report store publishes complete text reports and supplies the same recorded data to the metric tools.

Use separate managed directories for algorithms, tests, reports, build/scratch data, and operational logs. Keep runtime state in storage whose lifetime matches the Docker Sandbox runtime. The MCP process must reopen existing records when manually restarted. Validate the storage lifecycle against the actual sandbox before claiming R10.

Keep active runs isolated from deletions and report publication. Reserve IDs atomically and publish a report atomically. Record actual state transitions and failures. See the run and storage specs for unresolved behavior.
