# Codex implementation prompt

Implement Algorithm Lab in Nicolas-C-G/algorith-lab using Nicolas-C-G/Rust-utilities main/MCP as the Rust MCP baseline. Read AGENTS.md and all docs in this package. Review docs/OPEN-DECISIONS.md with me before implementing behavior that depends on those choices. Do not treat examples or proposed schema spellings as approval.

Use a new feature branch for the feature. Never commit directly to main and never make any commit without my explicit authorization. Leave your implementation as reviewable working-tree changes. Do not push without authorization.

Write, build, and test inside the target Docker Sandbox with preinstalled Java, C, Python and Rust toolchains. Keep cat and mkdir. Run the Rust MCP server inside the sandbox and expose its MCP URL to the host for Secure MCP Tunnel. Start the server manually.

Implement the tools in docs/specs/001-tools.md. The AI supplies algorithm source and creates the input data file when creating a test. Execute the selected test directly with the input file path argument. Return the report ID immediately and enforce the 180-second deadline measured from the run_tests tool call. Record sandbox CPU, RAM and disk activity before and during execution, attributed disk bytes for the algorithm and children, and elapsed execution time, stdout, stderr, exit status and runtime events. Apply the specified UTC ID and report filename. Require explicit report deletion and verify the separate MCP and Docker Sandbox restart behaviors.

Follow the implementation milestones. Run verification through the real entry points. Document tested setup, cleanup, troubleshooting and uninstall commands, record unverified checks with reasons, and show the final branch and diff summary. Stop before committing.
