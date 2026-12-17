# Implementation plan and task checklist

Implementation and verification are recorded below.

## Preflight on 2026-12-17

- Created `feature/algorithm-lab` from `docs/algorithm-lab-sdd` at `7f76128`. The checkout already had the draft directory renamed from `algorith-lab-sdd` to `algorithm-lab-sdd`. All 13 files matched HEAD byte for byte before this update.
- Reviewed `Nicolas-C-G/Rust-utilities` on `main` through GitHub. The local baseline checkout uses `feature/rust-mcp-sandbox`. In `MCP/Cargo.toml`, Rust 1.91 and rmcp 3.14.0 use stdio. Preserve descriptor-relative no-follow traversal, the 64 KiB regular UTF-8 file limit and owner-only mkdir from `MCP/src/main.rs`. Adapt discovery and negative cases from `MCP/tests/smoke.py` to HTTP.
- Host checks ran with `sbx version` (v0.56.0), `sbx ls` (inkling-local and rust-mcp stopped, neither linked to this checkout), and `sbx template ls` (two shell images, 070d866bdcea and bb486f6e1e1b, toolchains unknown). Use standalone sbx here. The Docker CLI lacks the sandbox subcommand.
- `tunnel-client profiles list` showed only rust-sandbox. `sbx port publish --help` documents loopback binding. No port was published and no tunnel was started.
- The owner approved CPU and RAM attribution, disk activity and report ID and status handling. The owner also requires a clean session after either restart. Deletion of active algorithms, tests and reports returns `busy`. Single-source programs using only standard libraries and one input file per test are approved. The calling AI assesses correctness.

## Verification on 2026-12-17

- M1. Decisions confirmed. Created algorithm-lab with sbx 0.56.0, 8 logical CPUs and approximately 7.4 GiB RAM. DHI Debian 13 required both the Debian and dhi.io package sources. GCC 14.2.0, Java 21.0.13.1, Python 3.14.11 and Rust 1.100.1 ran inside the sandbox. Host discovery through loopback returned all 16 tools. Generated a test tunnel profile under a temporary XDG_CONFIG_HOME with a dummy ID. The owner deferred live verification.
- M2. The HTTP suite exercised path rejection, mkdir, source validation, algorithm and test creation, filtering and linked deletion. The selection check created two inputs and ran only the second twice. The reports had distinct UTC IDs.
- M3. Four programs read the input file. With a 180-second budget the timeout test retrieved a report in 178.163 s, including partial output. cgroup.events showed populated 0 afterward. With 8 seconds, 512 MiB memory, 64 MiB disk and 32 KiB stdout the same test finished in 7.27 s. The synchronized disk probe identified vdb (254:16). A tmpfs child write need not produce block I/O. See README for counter scope.
- M4. Observed pending, busy on all three active deletions, compile failure, exit code 7, output truncation, report-backed metric equality and explicit report removal. Fixed reuse of a deleted report ID within its UTC second.
- M5. During an active run, restart cleared the algorithm, test, report and data directories and left populated 0. Two reports existed before sbx stop. After sbx run --detach, /run/algorithm-lab was absent before MCP launch and the toolchain remained installed. The restart test caught an inherited lock in an early build. Logs go to ignored log/app.
- M6. Branch feature/algorithm-lab. No commit or push. The original directory rename remains unstaged.

### Coverage limits

The installer steps were exercised incrementally. Full clean-checkout install, uninstall/reinstall, live tunnel, externally routed access, network opt-in, exhaustive resource pressure and simultaneous multi-run load remain unverified. The cgroup block counters can be absent for memory-backed writes. No hard real-time guarantee applies to OS stalls or report publication failures.

The optional sbx template save was interrupted after 12 minutes 42 seconds without a registered template. The provisioned sandbox restarted successfully. Host launch through ./start-lab.sh worked. The server owns a close-on-exec session lock. The original prompt remains for context. The subsequent owner decisions in OPEN-DECISIONS.md supersede earlier lifecycle text.

Final checks included the host stop script and a new launch with --timeout 8. Host discovery returned 16 tools and the new timeout. The active job disappeared on restart with populated 0. The file fixture verified a 65536-byte read and rejected oversized, non-UTF-8, symlink and FIFO inputs. A 1 MiB child write initially exposed that the outer namespace monitor missed I/O. Measuring the waited tree from the direct parent recorded 1048576 logical written bytes with 0 storage bytes on tmpfs. The full-length timeout was run before this accounting change. The short timeout was repeated afterward.
