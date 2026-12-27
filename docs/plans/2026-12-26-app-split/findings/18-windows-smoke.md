## Answer

Judgment: probably yes, in a Hyper-V VM; trial needed.

| Rank | Way | Verdict |
| --- | --- | --- |
| 1 | (ii) Hyper-V VM | needs a trial |
| 2 | (iv) stay on GitHub | proven, not wanted |
| 3 | (v) later runner machine | no smoke until then |
| 4 | (i) hidden desktop | needs a trial |
| 5 | (iii) second session | needs a trial, poor |
| - | runner service as now | impossible |

## Why headless

GPUI goes headless when its window check fails.
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui_platform_windows-0.3.0/src/platform.rs:L418-421`
>         if let Err(error) = check_can_show_windows(&environment) {
>             log::info!("starting headless: {error:#}");
>             return;
>         }

The check is the window station's `WSF_VISIBLE` flag.
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui_platform_windows-0.3.0/src/platform.rs:L1804-1804`
>     result.is_ok() && flags.dwFlags & WSF_VISIBLE as u32 != 0

Judgment: `CreateDesktop` under a service fails it; under `WinSta0` it passes.

It takes the first adapter giving a Direct3D 11 device.
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui_renderer_d3d11-0.3.0/src/directx_devices.rs:L115-116`
>     for adapter_index in 0.. {
>         let adapter: IDXGIAdapter1 = unsafe { dxgi_factory.EnumAdapters(adapter_index)?.cast()? };

DirectComposition is used unless `GPUI_DISABLE_DIRECT_COMPOSITION` is set.
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui_renderer_d3d11-0.3.0/src/directx_renderer.rs:L214-217`
>         let direct_composition = if disable_direct_composition {
>             None
>         } else {
>             let composition = DirectComposition::new(devices.dxgi_device.as_ref().unwrap(), hwnd)

Frame pacing uses `DwmFlush`.
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui_platform_windows-0.3.0/src/vsync.rs:L37-37`
>         let f = Box::new(|| unsafe { DwmFlush().is_ok() });

## What would disturb

Smoke windows are shown and activating by default.
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui-0.3.0/src/platform.rs:L3029-3030`
>             focus: true,
>             show: true,

Several run at once.
`crates/app/src/smoke/mod.rs:L194-196`
>     let jobs = std::thread::available_parallelism()
>         .map_or(2, std::num::NonZero::get)
>         .clamp(2, 4);

The WebView2 helper opens its own visible window.
`crates/app/src/webview.rs:L363-365`
>     let window = WindowBuilder::new()
>         .with_title(format!("Kiln: {title}"))
>         .build(&event_loop)

Notifications and sound are installed only outside scenarios.
`crates/app/src/main.rs:L234-237`
>         if scenario.is_none() {
>             #[cfg(windows)]
>             console::adopt_app_id(notifier::WINDOWS_APP_ID);
>             cx.set_global(notifier::Desktop(std::sync::Arc::new(notifier::OsNotifier)));

`activate_window` sends Alt and takes the foreground; smoke never calls it.
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/gpui_platform_windows-0.3.0/src/window.rs:L880-884`
>                 unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
> 
>                 // todo(windows)
>                 // crate `windows 0.56` reports true as Err
>                 unsafe { SetForegroundWindow(hwnd).as_bool() };

Judgment: `smoke/` has no clipboard, tray or sound call.

## The ways

**(ii) Hyper-V VM.** Hyper-V is already enabled (state 1).

`Get-CimInstance Win32_OperatingSystem, Win32_OptionalFeature; Get-Service vmms; Get-PSDrive` (selected fields)

```
RAM total GB: 31.2  free GB: 14.4
HypervisorPresent: True
Microsoft-Hyper-V-All state=1
vmms Running
C: free GB 321
D: free GB 223
```

Judgment: needs a guest with auto-logon, `run.cmd` instead of a service, and the job gate.

Judgment: it should render, as GitHub's VMs do.

Judgment: about 5 GB RAM, 4 vCPUs, 60 GB disk, half a day.

Judgment: unnoticed, survives logoff, best isolation.

The guest needs its own licence per https://altaro.com/hyper-v/?p=21754 (secondary source).

**(i) Hidden desktop.** Judgment: needs a helper in his session starting the runner on a new desktop.

Only one `WinSta0` desktop is visible and receives input, per https://learn.microsoft.com/en-us/windows/win32/winstation/desktops.

Judgment: unseen and cheap, but DWM composition is unproven, it stops at logoff, and granting `kiln-ci` his window station weakens separation.

**(iii) Session for `kiln-ci`.** Judgment: setup switches his screen, reboot loses it, and it may not draw.

UI tests fail in disconnected RDP sessions per https://support.smartbear.com/testleft/docs/using/running-tests/remote-computers/rdp/running-tests-while-keeping-remote-computer-unlocked.html.

**(iv) GitHub.** Judgment: no setup.

`rtk gh run view <id> --json jobs` for runs 51906850987 and 51905419389

```
51906850987 smoke (windows-latest) success 06:08:27Z 06:08:58Z  (smoke step 06:08:31 to 06:08:56)
51905419389 smoke (windows-latest) success 05:55:45Z 05:56:17Z  (smoke step 05:55:49 to 05:56:16)
```

Judgment: about 31 s per job.

**(v) Later machine.** Judgment: same auto-logon setup.

## Coverage lost without it

Smoke is the only check of real windows.
`crates/app/src/e2e.rs:L12-12`
> //! (refused when `CI` is set). `--smoke` stays: it is the only check of real windows.

Windows end-to-end screenshots are never compared.
`crates/app/src/e2e.rs:L6-7`
> //! - Windows: no headless renderer in `gpui_platform`. The wgpu one is used when the machine
> //!   has Vulkan or GL, only to write PNGs; its output depends on the GPU, so nothing is compared.

Judgment: other platforms miss Direct3D, DirectComposition or WebView2.

Judgment: smoke probably found the Windows-only stack overflow fixed in fc1f3c8.
`crates/app/build.rs:L3-4`
> /// At `if …`: Windows gives the main thread 1 MiB, which drawing the cards panel overflows in a
> /// debug build; this is the 8 MiB that Linux and macOS give.

## Unverified

I tried no VM, hidden desktop or second session.

I did not check a LocalSystem service on session 0's `WinSta0`.

Also unchecked: licence text, Windows Sandbox (disabled), existing VMs, the later machine's system.

I found no source on `SendInput` from an inactive desktop.
