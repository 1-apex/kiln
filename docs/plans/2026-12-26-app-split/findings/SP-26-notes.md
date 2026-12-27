# SP-26 notes (commit b5ab542, Windows 10, 16 threads)
- Raw seconds, const 3..7: 2.717, 2.481, 2.471, 2.500, 2.446. Median 2.481; before 11.601. Halved (4.962 <= 11.601).
- One run (const 2, 4.583 s) thrown away: kiln-win-3 busy before and after.
- Method as SP-02: CARGO_BUILD_JOBS=4 NEXTEST_TEST_THREADS=4, nice -n 10, not through rtk. Warm full run: 2138 passed, 5 skipped.
- cargo Finished per run: 1.67, 1.46, 1.45, 1.49, 1.45 s; 31 passed, 76 skipped.
- SP-28 goes ahead: ticker_model, terminal_header, writes move too.
- Constants 3 to 7 were timed, not the sub-plan's 2 to 6: the run with 2 overlapped a runner job and was discarded, and the next values were used.

## Per-run output (copied from command output, not a saved log)
Discarded run, constant 2 (inline command before time.sh; its output did not print the constant):
```
--check before 17:22:22: busy=[kiln-win-3 ] procs=[Runner.Worker.exe cargo.exe rustc.exe ]
--check after 17:22:28: busy=[kiln-win-3 ] procs=[Runner.Worker.exe cargo.exe rustc.exe ]
exit=0 wall=4.583
```
Counted runs (time.sh):
```
check before 17:23:00 busy=[] procs=[]
check after 17:23:04 busy=[] procs=[]
runA exit=0 wall=2.717 TIMING=const TIMING: u32 = 3
check before 17:23:11 busy=[] procs=[]
check after 17:23:15 busy=[] procs=[]
runB exit=0 wall=2.481 TIMING=const TIMING: u32 = 4
check before 17:23:16 busy=[] procs=[]
check after 17:23:19 busy=[] procs=[]
runC exit=0 wall=2.471 TIMING=const TIMING: u32 = 5
check before 17:23:21 busy=[] procs=[]
check after 17:23:24 busy=[] procs=[]
runD exit=0 wall=2.500 TIMING=const TIMING: u32 = 6
check before 17:23:25 busy=[] procs=[]
check after 17:23:29 busy=[] procs=[]
runE exit=0 wall=2.446 TIMING=const TIMING: u32 = 7
```
