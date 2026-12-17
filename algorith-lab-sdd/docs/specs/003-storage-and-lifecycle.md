# Storage, reports and lifecycle

Use UTC and issue IDs in YYYYMMDD-HHMMSS format. Use ID-algorithm-stem.txt for the report. A run of sort.py with ID 20261217-173000 yields 20261217-173000-sort.txt. Check names and IDs before using them in filesystem operations.

Explicit delete_report is the operation that removes a report during a sandbox session. Deleting the related test or algorithm leaves the report readable. Reports should include sufficient identity metadata to remain meaningful after that deletion.

Restarting only the MCP manually preserves files. Restarting Docker Sandbox clears lab runtime data and invalidates previous report IDs. Server startup is manual. Test that this boundary works on the target Docker Sandbox rather than assuming a particular directory clears on restart.
