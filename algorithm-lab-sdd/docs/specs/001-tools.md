# MCP tools

The owner approved these names and snake_case fields. Lab tools return JSON text. The original cat and mkdir retain their text responses.

| Tool | Input | Outcome |
|---|---|---|
| cat | Relative path | Existing bounded UTF-8 file read |
| mkdir | Relative path | Existing restricted directory creation |
| create_algorithm | Filename, language, source text | Store one AI-authored standard-library-only source file and return an algorithm ID |
| delete_algorithm | Algorithm ID | Delete selected algorithm and linked tests and preserve existing reports or return `busy` while in use |
| create_test | Algorithm ID, input filename, input data | Store a test and its single AI-generated input file, return test ID |
| delete_test | Test ID | Delete selected test and preserve existing reports or return `busy` while in use |
| run_tests | Test ID | Immediately return the report ID on acceptance or `busy` on ID collision |
| retrieve_report | Report ID | Return the full published report, `pending` or `not_found` |
| algorithm_cpu | Report ID | Return recorded CPU fields |
| algorithm_ram | Report ID | Return recorded RAM fields |
| algorithm_disk_usage | Report ID | Return disk activity and attributable read/write bytes |
| delete_report | Report ID | Explicitly delete the selected report or return `busy` while in use |
| get_lab_settings | None | Read the effective [session settings](../SECURITY.md#session-settings) without modifying them |
| list_algorithms | None | List algorithm IDs, filenames and languages |
| list_tests | Optional algorithm ID | List saved tests, filtered by algorithm when supplied |
| list_reports | None | List report IDs and execution statuses |

## Required create_test tool description note

“Create a benchmark test for an existing algorithm file and save the input data supplied by the AI. The test runs the algorithm file directly with the input file path as an argument. It produces a resource and runtime report without generating a separate tester program.”

The AI calling MCP writes source and generates inputs. The MCP stores the submitted data and executes the file. The project smoke tests validate the lab itself.
