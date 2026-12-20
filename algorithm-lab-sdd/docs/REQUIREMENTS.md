# Requirements and acceptance

| ID | Requirement | Observable acceptance |
|---|---|---|
| R1 | One Rust MCP lab inside Docker Sandbox, with preinstalled Java, C, Python, and Rust toolchains | Compile the MCP inside the sandbox and demonstrate one small standard-library program in each language |
| R2 | Keep cat and mkdir. The host reaches the MCP URL and connects it to ChatGPT through Secure MCP Tunnel | Verify tool discovery locally and through the tunnel, and verify the endpoint is reachable only through the intended host access path |
| R3 | AI supplies source and creates a test with input data. The test directly invokes its matching algorithm with the input file path as an argument | Demonstrate that a program reads that file and that the lab executes the selected test alone |
| R4 | run_tests returns a UTC report ID immediately. The complete run has a configurable deadline (default and maximum 180 seconds) from the tool invocation | Demonstrate ID receipt while a program is still running, and deadline behavior for build and execution |
| R5 | Record baseline sandbox CPU, RAM, and disk before executing the test. Record sandbox metrics during execution and wall-clock execution time | Show both phases, units and sampling windows in the report |
| R6 | Record disk busy activity and bytes read and written by the algorithm and its child processes | Distinguish backing-device activity from attributable byte counters, include a child-process fixture and disclose unavailable counters |
| R7 | Report stdout, stderr, exit status when available, and runtime events including start, stop and timeout where applicable | Verify success, nonzero exit and timeout reports, including partial output already captured |
| R8 | UTC report ID YYYYMMDD-HHMMSS and filename ID-algorithm-stem.txt | For sort.py, verify a filename such as 20261217-173000-sort.txt |
| R9 | Retrieve saved reports and CPU/RAM/disk metrics by ID. Reports require explicit deletion within a session | Delete source and test, verify the report is still accessible, then explicitly delete the report |
| R10 | Restarting either MCP or Docker Sandbox terminates all lab workloads and clears all agent-generated runtime data. Start MCP manually | Verify both reset boundaries with actual files and documented commands |
| R11 | Fresh branch per feature and explicit authorization before committing | Show branch and working-tree diff for review |
