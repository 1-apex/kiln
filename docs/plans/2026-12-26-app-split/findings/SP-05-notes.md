# SP-05 notes

- Old wrapper lines for the settings file: `export RC='C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\rc.exe'`; `export RUSTC_WRAPPER="$USERPROFILE/tools/sccache-0.23.0/sccache.exe"`; `export SCCACHE_CACHE_SIZE=30G SCCACHE_BASEDIRS_GIT_ROOT=true SCCACHE_IGNORE_SERVER_IO_ERROR=1`.
- The old wrapper set them only if `RC` was unset / sccache existed; the settings file is not written yet.
- `check.sh` sources the settings before parsing arguments, then loops on `slot.sh "${KILN_PC_SLOTS:-4}" bash steps.sh ...`, `KILN_POLL` seconds apart on 75.
- `slot.sh` without `flock` needs `powershell.exe`, so `check.sh` does not run on macOS (CI skips script tests there).
- Tests of anything that runs `check.sh` must set `KILN_SLOT_PREFIX`, `XDG_RUNTIME_DIR` and `KILN_CHECK_SETTINGS` (see `tests/narrowing.sh`).
- `slot.ps1` reads `GetCommandLineArgs()`, not `$args` (`-File` splits `-x:y`). Git Bash still converts `/...` arguments to Windows paths.
- The Linux (`flock`) branch and its `slots.sh` cases ran on the build machine at `20b7c1f`: overflow 14 ok, slots 18 ok.
