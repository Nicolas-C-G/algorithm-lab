# Security constraints

The MCP endpoint is host-visible for the tunnel, and the host holds the tunnel credentials. Keep credentials, host files and the source checkout outside submitted code's accessible runtime view. Validate host reachability, verify the intended connection scope and keep MCP startup manual.

The compiler and program process boundaries both handle submitted source. Use fixed executable and argument construction, confined run paths, bounded output, and controlled termination. Preserve the existing cat and mkdir path validation, including traversal and symlink protections. Keep operational logs free of credentials and sensitive payloads. Report stdout and stderr as explicitly requested and treat them as untrusted text.

Verify the actual isolation and measurement capabilities in the target sandbox. Verify that the sandbox enforces the configured limits and network policy before enabling submitted code execution.

## Session settings

The operator sets limits when manually starting the lab with `./start-lab.sh`. Omitted options use the defaults below. Settings remain fixed until restart. Restarting clears the lab, including saved reports.

| Startup option | Default | Scope |
|---|---|---|
| `--memory` | 1 GiB | Per run |
| `--disk` | 256 MiB | Per run |
| `--max-processes` | 64 | Per run |
| `--stdout-limit` | 1 MiB | Per run |
| `--stderr-limit` | 1 MiB | Per run |
| `--timeout` | 180 seconds | Entire run from tool invocation, maximum 180 seconds |
| `--max-concurrent-runs` | 1 | Lab session |
| Workload internet access | Disabled | Configurable at startup |

The read-only `get_lab_settings` tool reports effective limits and workload internet access. It exposes no credentials and cannot change settings.
