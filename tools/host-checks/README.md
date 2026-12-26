# Check RSP result routing and DMA assertions on the host

Run `tools/host-checks/check.sh` from the repository root with Bash, Python 3 and a stable Rust compiler. Add `--baseline` to exercise the original RSP fixture too. That option needs commit 2084333b in local Git history.

The baseline routes V2, V2, V3 and V4 to the four checks. A wrong V5 result survives. The updated code observes V2 through V5 once each. The fixture extracts the assembler methods and test bodies, supplies known arithmetic results, and corrupts individual results and stores. A surviving fault or a failure at the wrong assertion stops the check.

The DMA fixture extracts check_distinct_rows directly from the working tree. Each bank and direction gets a clean run, ten faults and a recovery run. Faults include individual missing rows, swapped rows, zero skip, a bad final word and guard corruption. The fixture checks the reported word.

These single-threaded host models exercise the assertions. They make no claims about divider arithmetic, DMA timing or physical N64 behavior. The source extraction depends on the current Rust declarations. Review the extraction if those change.
