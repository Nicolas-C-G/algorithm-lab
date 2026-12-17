# Runs and metrics

## Execution contract

Each run selects one saved test by ID. Start a monotonic deadline at tool invocation and include preparation, compilation when applicable, execution, cleanup and report finalization in the 180-second budget. Reserve time for cleanup and report publication. Terminate and reap the workload and its descendants at timeout. Use a separate monotonic timer for the algorithm execution duration. A build failure must render an intelligible report with execution fields marked unavailable.

## Metrics

| Scope | Phase | Record |
|---|---|---|
| Sandbox | Before algorithm execution | CPU, RAM and backing disk busy activity |
| Sandbox | During algorithm execution | CPU, RAM and backing disk busy activity |
| Algorithm and descendants | During algorithm execution | Attributable bytes read and bytes written |
| Algorithm | Execution | Monotonic elapsed time, stdout, stderr and exit outcome |

Specify units, sample windows, aggregation and the exact semantics of counters before finalizing the implementation. Backing disk busy activity may include other workloads. Preserve this distinction in labels. Process-tree I/O needs bookkeeping that includes short-lived children and prevents counting a child's I/O twice. A collector that cannot observe the requested scope must surface the limitation and must not substitute zero or a whole-device count. Document how caching and filesystem backing affect the chosen counters.

Include timestamped start, stop and timeout events when applicable. The report must remain useful on compilation failure, runtime failure, measurement failure and timeout. Keep stderr separate from stdout and runtime events.
