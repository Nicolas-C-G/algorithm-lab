# Security constraints

The MCP endpoint is host-visible for the tunnel, and the host holds the tunnel credentials. Keep credentials, host files and the source checkout outside submitted code's accessible runtime view. Validate host reachability, verify the intended connection scope and keep MCP startup manual.

The compiler and program process boundaries both handle submitted source. Use fixed executable and argument construction, confined run paths, bounded output, and controlled termination. Preserve the existing cat and mkdir path validation, including traversal and symlink protections. Keep operational logs free of credentials and sensitive payloads. Report stdout and stderr as explicitly requested and treat them as untrusted text.

Verify the actual isolation and measurement capabilities in the target sandbox. Resolve outbound networking and resource limits with the owner before enabling submitted code execution.
