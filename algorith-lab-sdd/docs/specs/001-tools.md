# MCP tools

Names and field names below are proposed interface spellings where the owner supplied only a capability name. Preserve the explicitly named run_tests, cat and mkdir.

| Tool | Input | Outcome |
|---|---|---|
| cat | Relative path | Existing bounded UTF-8 file read |
| mkdir | Relative path | Existing restricted directory creation |
| create_algorithm | Filename, language, source text | Store AI-authored source and return an algorithm ID |
| delete_algorithm | Algorithm ID | Delete selected algorithm and preserve existing reports |
| create_test | Algorithm ID, input filename, input data | Store a test and its AI-generated input file, return test ID |
| delete_test | Test ID | Delete selected test and preserve existing reports |
| run_tests | Test ID | Start the selected test and immediately return report ID |
| retrieve_report | Report ID | Retrieve the saved report text |
| algorithm_cpu | Report ID | Return recorded CPU fields |
| algorithm_ram | Report ID | Return recorded RAM fields |
| algorithm_disk_usage | Report ID | Return disk activity and attributable read/write bytes |
| delete_report | Report ID | Explicitly delete the selected report |

## Required create_test tool description note

“Create a benchmark test for an existing algorithm file and save the input data supplied by the AI. The test runs the algorithm file directly with the input file path as an argument. It produces a resource and runtime report without generating a separate tester program.”

The AI calling MCP writes source and generates inputs. The MCP stores the submitted data and executes the file. The project smoke tests validate the lab itself.
