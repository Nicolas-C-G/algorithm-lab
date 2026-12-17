# Decisions for owner review

| Decision | Question |
|---|---|
| CPU and RAM attribution | Do we keep per-algorithm and child-process CPU and RAM alongside the sandbox measurements? Which CPU statistic and RAM aggregation should the report expose? |
| Disk activity | Which backing device represents sandbox I/O where multiple devices or virtual storage are visible? Validate available counters on the target before selecting an implementation |
| Report IDs and status | When a second run would receive an already reserved UTC ID, should run_tests return busy? What response should retrieve_report return before the report is ready? |
| Pending jobs | What should happen to an active job if the MCP is manually restarted? Should delete operations refuse when an active job references their record? |
| Program packaging | Are all programs single-source-file submissions? Are expected-output checks in scope? |
| Access and resource controls | Is this one trusted ChatGPT user? Should workloads have outbound networking disabled? Choose RAM, output, disk and process limits after confirming available controls |
| Tool discovery and inputs | Are list tools in scope? Can one saved test contain multiple input files or repetitions, or exactly one execution with one file? |
| Setup | Who provides the preinstalled sandbox image, and which package/compiler versions must it contain? Confirm the host-only URL, tunnel profile and whether any additional authentication is required |
