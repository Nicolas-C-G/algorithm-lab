# Verification

| Area | Required verification |
|---|---|
| Build | Check preinstalled toolchain versions. Run formatting, lint, locked build and test commands inside Docker Sandbox |
| Languages | For each language, run one standard-library source file. Verify the sole argument is the saved input path and that stdout and stderr are reported separately without a correctness verdict |
| Selection | Two saved tests. Run one ID and show that only that fixture executes |
| Listing and repetitions | Discover all three listing tools. Check algorithm metadata and filtered and unfiltered test lists. Run the same test twice in separate accepted calls and verify two executions, distinct report IDs and independent statuses in list_reports |
| Reports | Immediate ID, UTC naming, stdout, stderr, exit status, event timestamps, and report-backed metric tools |
| Metrics | Baseline and runtime phases, disk busy sampling, and an ordinary workload with child-process I/O. Verify units and handle unsupported counters |
| Failures | Invalid paths, missing IDs, compile failure, nonzero exit, timeout and partial output |
| Session settings | Check defaults and overrides via get_lab_settings, verify actual enforcement and network isolation, reject timeouts above 180 seconds and confirm changes require restart |
| Deadline | Use a controllable clock for boundary tests and verify one real sandbox timeout including descendant cleanup |
| Active deletion | During execution and report publication, verify all three delete tools return `busy` for active records. Verify the run completes and explicit deletion succeeds afterward |
| Lifecycle | Verify explicit deletion within a session and uninstall/reinstall. Independently restart MCP and Docker Sandbox with a running child process and saved files. Verify no workloads or agent files remain, old IDs fail and project files survive |
| Connectivity and logs | Clean-checkout smoke through host then tunnel. Validate normal and startup-failure logs and confirm scope of MCP endpoint access |

Record commands, actual output, tool versions, environment, and anything blocked. See PLANS.md for observed results and remaining checks.
