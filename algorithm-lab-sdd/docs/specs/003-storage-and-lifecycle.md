# Storage, reports and lifecycle

Use UTC and issue IDs in YYYYMMDD-HHMMSS format. Use ID-algorithm-stem.txt for the report. A run of sort.py with ID 20261217-173000 yields 20261217-173000-sort.txt. Check names and IDs before using them in filesystem operations.

Explicit delete_report is the operation that removes a report during a lab session. Deleting the related test or algorithm leaves the report readable. Reports should include sufficient identity metadata to remain meaningful after that deletion.

## Session reset

Restarting either the MCP server or Docker Sandbox independently ends the session. Terminate all agent-started processes, including compilers and descendants. Remove all agent-generated files across all users of the lab, including source, tests, inputs, reports, directories, build artifacts, scratch files and captured output. Invalidate prior IDs. Do not resume jobs or recover interrupted reports.

Keep the project checkout, installed tools and host tunnel configuration outside the cleanup scope. Start MCP manually and verify cleanup before accepting requests, including after an unclean shutdown.

## Report IDs and status

- Reserve the UTC ID atomically. If the ID is already reserved or belongs to a saved report, return `busy` without starting another run or overwriting the report. The caller can retry after one second.
- While a reserved run is awaiting report publication, `retrieve_report` returns `pending`. For an unknown ID it returns `not_found`.
- Once publication completes, return the full report even if execution failed. Preserve available metrics, error details and exit status when available.

## Active records

From run reservation through report publication, return `busy` for attempts to delete the selected algorithm, its selected test or the reserved report. Leave the records and run unchanged. Check active references atomically with deletion so a concurrent run cannot lose its inputs. Release protection when no active run references the record. Session reset still terminates workloads and clears all records.
