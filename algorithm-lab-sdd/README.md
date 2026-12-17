# Algorithm Lab

A Rust MCP laboratory for compiling and running small Java, C, Python, and Rust programs inside Docker Sandbox and reporting CPU, memory, disk activity, and elapsed execution time.

Repository: https://github.com/Nicolas-C-G/algorith-lab

This specification package is ready for review. Read [requirements](docs/REQUIREMENTS.md), then [open decisions](docs/OPEN-DECISIONS.md). Use [the Codex prompt](CODEX_PROMPT.md) after reviewing the package.

## Intended local workflow

1. Provision one Docker Sandbox with Rust/Cargo, a C compiler, a JDK, and Python preinstalled. Record and verify versions.
2. Write the MCP project files in the sandbox development workspace, build and test inside the sandbox, and start the server manually.
3. Verify the MCP endpoint from the Ubuntu host, configure Secure MCP Tunnel on the host, and connect from ChatGPT.
4. Create an algorithm and a test with an input file. Run the chosen test, collect its ID, and retrieve its report.
5. Check startup and runtime logs. Document stop, restart, and uninstall with the exact verified commands and the effect of each operation on data.

See [plans](docs/PLANS.md) for implementation and handoff requirements.
