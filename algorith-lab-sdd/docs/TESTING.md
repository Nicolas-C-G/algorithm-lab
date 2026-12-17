# Verification

| Area | Required verification |
|---|---|
| Build | Check preinstalled toolchain versions. Run formatting, lint, locked build and test commands inside Docker Sandbox |
| Languages | One runnable Java, C, Python and Rust program reading a data file path |
| Selection | Two saved tests. Run one ID and show that only that fixture executes |
| Reports | Immediate ID, UTC naming, stdout, stderr, exit status, event timestamps, and report-backed metric tools |
| Metrics | Baseline and runtime phases, disk busy sampling, and an ordinary workload with child-process I/O. Verify units and handle unsupported counters |
| Failures | Invalid paths, missing IDs, compile failure, nonzero exit, timeout and partial output |
| Deadline | Use a controllable clock for boundary tests and verify one real sandbox timeout including descendant cleanup |
| Lifecycle | MCP restart preserves files, Docker Sandbox restart clears runtime data, report deletion is explicit, and uninstall/reinstall works as documented |
| Connectivity and logs | Clean-checkout smoke through host then tunnel. Validate normal and startup-failure logs and confirm scope of MCP endpoint access |

Record commands, actual output, tool versions, environment, and anything blocked. Tests are planned and have not been executed.
