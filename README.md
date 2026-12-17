# Algorithm Lab

Run one standard-library source file against one input file from a Rust MCP server. The host connects to `http://127.0.0.1:8080/mcp` through Docker Sandbox. The server supports one trusted operator. No authentication is provided to other processes on the same host.

## Install and run

Use an Ubuntu host with Docker Sandboxes (`sbx`), Python 3 and a trusted checkout. Run these commands at the repository root. Install only once on a new machine. The development sandbox is already provisioned.

```bash
./install-lab.sh
./start-lab.sh
```

The installer creates the dedicated sandbox, allows the six package domains listed in the script, installs JDK 21, GCC, Rust stable and the runner dependencies and builds with Cargo.lock. For an optional reusable image, stop the sandbox and run `sbx template save algorithm-lab algorithm-lab-tools:local`. The snapshot did not complete on the development host. The shared checkout must stay trusted because provisioning and runner setup use sandbox sudo. Never run serve.sh, provision.sh or runner.py directly on the host.

Start manually in the foreground. To change settings, stop and start again. **Both server and sandbox restart discard every lab record, including completed reports.** Save anything needed outside the lab beforehand. In another terminal use

```bash
tail -f log/app
python3 tests/smoke.py
./stop-lab.sh
./start-lab.sh --memory 512MiB --disk 64MiB --stdout-limit 32KiB --timeout 8
```

See [session settings](algorithm-lab-sdd/docs/SECURITY.md) for defaults. The optional `--internet` flag shares sandbox networking with workloads, subject to Docker policy. Leave it off to isolate network access. The read-only `get_lab_settings` returns byte counts, seconds and concurrency. Storage is a page-rounded tmpfs shared across compilation and execution. Memory and process limits apply to each stage and include launcher overhead. Thread counts contribute to the process limit.

## Usage

See the [tool catalog](algorithm-lab-sdd/docs/specs/001-tools.md). Use lowercase language names and matching extensions. Java needs an unpackaged main class matching the filename. Use a simple identifier for Rust source stems. Supply source and input as UTF-8 strings.

1. Call `create_algorithm` with `filename`, `language` and `source`.
2. Call `create_test` with `algorithm_id`, `input_filename` and `input_data`.
3. Call `run_tests` with `test_id`. Retry a busy response after one second. Poll `retrieve_report` with `report_id` until publication.
4. Read the JSON text report or query its recorded metrics. Treat output as untrusted. The calling AI evaluates correctness. Deleting an algorithm removes its tests. Reports remain until explicit deletion or session reset.

The baseline cat and mkdir operate in an independent private data directory. Reports are written under /run/algorithm-lab/reports inside the sandbox. No submitted source or input belongs in the checkout.

## Accounting

The supervisor uses private mount, PID, user and network namespaces, a read-only toolchain view, a separate size-limited workspace and cgroup v2. The compiler and program get separate groups. Only standard-library submissions are supported. This is a submission contract, not a source-code import checker.

- The total timeout starts at invocation. The runner reserves 10% up to two seconds for cleanup and publication. Its stage timers include launch overhead. Start, stop and timeout events use UTC.
- Baseline covers roughly 50 ms. Runtime sampling targets 25 ms. Each section includes its observed duration and sample count. CPU percentages use deltas over the full window and the highest observed interval. Sandbox CPU uses VM ticks excluding idle and I/O wait. Tree CPU uses cgroup CPU time with 100% per logical core.
- Memory means are time-weighted. VM memory uses total minus available. Tree memory uses cgroup charges including cache and kernel memory, with memory.peak for the high-water mark. Short runs can have few samples.
- A synchronized probe identifies the VM writable layer. Its busy percentage includes unrelated activity. Tree bytes and rates use cgroup io.stat. Memory-backed writes and cached reads may generate no block transfers. When counters are absent, the report explains why. Separate waited_tree_io fields use the direct parent’s /proc/self/io deltas after wait, including waited children and pipes. Never add these to block totals.

## Verify and troubleshoot

```bash
sbx ls
sbx exec algorithm-lab bash -c 'source ~/.cargo/env; export CARGO_TARGET_DIR=/tmp/target; cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked && cargo build --locked'
sbx exec algorithm-lab python3 tests/smoke.py suite repeat files child
sbx exec algorithm-lab python3 tests/smoke.py timeout
sbx exec algorithm-lab cat /sys/fs/cgroup/algorithm-lab/cgroup.events
```

Smoke tests create records. Use a fresh session. The timeout test takes about 178 seconds with defaults. Check log/app for build and runtime diagnostics. For a refused connection check sbx ls, the loopback binding and the startup log. For missing toolchains check package rules with `sbx policy ls algorithm-lab`. Missing cgroup or namespace support requires fixing the sandbox before execution.

## Optional Secure MCP Tunnel

On the host, supply a dedicated tunnel ID and make CONTROL_PLANE_API_KEY available through your host secret manager. Keep credentials outside the sandbox. The profile uses health port 8081.

```bash
./configure-tunnel.sh "$TUNNEL_ID"
tunnel-client doctor --profile algorithm-lab
tunnel-client run --profile algorithm-lab
```

Stop the foreground tunnel with Ctrl-C. Live tunnel verification is pending by request.

## Stop and uninstall

```bash
./stop-lab.sh
sbx stop algorithm-lab
```

Stopping the sandbox discards session data. To uninstall, use `sbx rm algorithm-lab` and optionally `sbx template rm algorithm-lab-tools:local`. Remove only the dedicated host tunnel profile if created. The host checkout and log/app remain. A fresh installation can use install-lab.sh after removing the old sandbox and template. See [verification notes](algorithm-lab-sdd/docs/PLANS.md) for tested steps and limitations.
