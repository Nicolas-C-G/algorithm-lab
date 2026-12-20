# Runs and metrics

## Execution contract

Each accepted `run_tests` call selects one saved test by ID for a single execution and produces an independent report. Repeat the call for additional runs. Start a monotonic deadline at tool invocation and include preparation, compilation when applicable, execution, cleanup and report finalization in the configured timeout (default and maximum 180 seconds). Reserve time for cleanup and report publication. Terminate and reap the workload and its descendants at timeout. Use a separate monotonic timer for the algorithm execution duration. A build failure must render an intelligible report with execution fields marked unavailable.

## Program packaging

Accept one Java, C, Python or Rust source file per algorithm using only its standard library. Each test stores one input file. Invoke the program directly with the input path as its sole argument. Do not generate a tester or compare output against an expected result. Report stdout, stderr and exit status so the calling AI can assess correctness.

## Metrics

| Scope | Phase | Record |
|---|---|---|
| Sandbox | Before algorithm execution | CPU, RAM and backing disk busy activity |
| Sandbox | During algorithm execution | CPU, RAM and backing disk busy activity |
| Sandbox | Immediately after execution | RAM in MiB |
| Algorithm and descendants | During algorithm execution | CPU, RAM and attributable bytes read and bytes written |
| Algorithm | Execution | Monotonic elapsed time, stdout, stderr and exit outcome |

Specify units, sample windows, aggregation and the exact semantics of counters before finalizing the implementation. Backing disk busy activity may include other workloads. Preserve this distinction in labels. Process-tree I/O needs bookkeeping that includes short-lived children and prevents counting a child's I/O twice. A collector that cannot observe the requested scope must surface the limitation and must not substitute zero or a whole-device count. Document how caching and filesystem backing affect the chosen counters.

Include timestamped start, stop and timeout events when applicable. The report must remain useful on compilation failure, runtime failure, measurement failure and timeout. Keep stderr separate from stdout and runtime events.

## CPU and RAM attribution

The owner approved separate measurements for the sandbox and the algorithm process tree. Record the available logical core count and the CPU capacity available to the sandbox.

- Record baseline sandbox CPU utilization and RAM before execution. During execution, report average and peak observed CPU utilization and RAM for each scope. Record sandbox RAM again immediately after execution.
- Express sandbox CPU utilization as a percentage of total available sandbox CPU capacity. For the algorithm and all descendants combined, 100% represents one fully utilized logical core. Four fully utilized cores yield 400%.
- Report user, system and total CPU time in seconds for the algorithm and its descendants. Keep wall-clock execution time separate.
- Report RAM in MiB. Aggregate concurrent usage across the process tree before computing the average and peak. Avoid counting shared memory twice where supported and disclose any limitations.
- Document sampling intervals and averaging methods. Mark unavailable measurements with a reason, including when a run is too short to obtain a valid sample.

## Disk activity

- Automatically identify the device backing the workload directory. Validate the mapping and counters in the target sandbox. If multiple devices are visible and the backing device cannot be identified reliably, explain why device utilization is unavailable.
- Report baseline disk busy percentage before execution, then average and peak observed busy percentages during execution. Calculate the average over the full execution window and the peak over individual sampling intervals. Identify the device and sampling windows.
- Report total bytes read and written by the algorithm and its descendants. Calculate average read and write throughput separately in bytes per second by dividing each total by elapsed execution time in seconds.
- Explain missing counters or invalid measurement windows for each affected metric. Report independently available measurements even when device utilization or process attribution is unavailable.
