# Experimental Frame Warp for San AMD-Enhanced

Base commit 7faa45ffe7acfd1fcb669e62bfd548f2598741fd on main. This is an independent D3D12 implementation. No NVIDIA runtime is needed for the warp.

## Build on Windows x64

Use a short extraction path, Rust via rustup, Visual Studio C++ desktop tools, the Windows SDK including x64 DXC, and .NET Framework 4.x with WPF. Run `./Build-FrameWarp.ps1` from Developer PowerShell at the source root. The script follows the repository's release build for the launcher, runtime and replacement shaders. It stages an update under `target/frame-warp`. Copy the contents into a **separate copy** of a matching working San installation, preserving its runtime dependencies. No game files, vendor DLLs or prebuilt binaries are bundled. Keep the original installation for rollback.

If using the patch instead of the source ZIP, run `git apply --check San-FrameWarp-Controller.patch` then `git apply San-FrameWarp-Controller.patch` from the base checkout before building.

## First test

1. In SanLauncher select **Auto Detect** or **Controller** in Input Mode. Use XInput mode for an 8BitDo controller. A streamed controller must appear as a pad on the Windows host. Mouse setup is optional.
2. Search settings for **Frame Warp**. Enable **Frame Warp (experimental)** and **Frame Warp controller**. Start with frame generation disabled. Set the controller deadzone to match the game and match any inverted Y setting. Relaunch after changes.
3. Rotate the camera with the right stick. Look for “Frame Warp: first controller rotation” in the log. Check slow pans, aiming, rapid reversals, stops, pause menus, disconnect and reconnect. If stops feel abrupt, try 4 or 8 ms. Increase the deadzone for drift. The log confirms sampling only.
4. For XeSS, verify a working XeSS FG setup alone first. Use the existing Intel runtime directory in LARP_XESS_PATH, LARP_XESS_FG=2 and a layer upscaler providing motion and depth. Then enable Allow Frame Warp with XeSS FG alongside the two switches above and compare the same scene. Verify FG stays active, check edges and moving objects for trails, and check timing with a high-speed camera if available. Turn off Allow Frame Warp with XeSS FG if there is ghosting or instability. The switch itself does not start XeSS.
5. Disable the master Frame Warp switch to restore the normal path. For direct larp launches the switches correspond to LARP_FRAME_WARP=1 and LARP_FRAME_WARP_XESS=1. The launcher writes both from saved settings.

## Tuning and limits

The first gamepad slot with right-stick movement beyond the radial deadzone drives a small visual rotation. GameInput polls every 8 ms nominally. Input older than 50 ms is ignored. The estimate uses camera rotation and FOV from recent layer upscaler dispatches when available. Otherwise it uses a fixed speed estimate. Fast camera changes, custom curves or automatic cameras can cause a mismatch. The lead setting is a prediction horizon and does not measure latency savings.

The controller design draws on the [VODKA project’s published controller notes](https://github.com/tomk134/vodka-reflex2-framewarp-public). This package uses San's existing input and rendering paths. No VODKA binaries are required.

Native mouse input enabled in F10 takes priority on frames with pending mouse movement. The shader rotates the primary scene. It clamps uncovered edges. Separate interface planes are drawn afterward. Embedded HUD elements may move. This is an approximation without depth reconstruction. It cannot accelerate simulation, clicks or object motion. Sampling occurs at command recording, before GPU execution. Queuing or the extra draw can outweigh any benefit.

| Variable | Default | Range |
|---|---|---|
| LARP_FRAME_WARP_PAD | 1 | 0 disables controller prediction |
| LARP_FRAME_WARP_PAD_MS | 12 | 0 to 30 ms |
| LARP_FRAME_WARP_PAD_DEADZONE | 0.18 | 0 to 0.9 |
| LARP_FRAME_WARP_PAD_INVERT_Y | 0 | 1 for inverted Y |
| LARP_FRAME_WARP_GAIN | 0.65 | 0 to 1 |
| LARP_FRAME_WARP_MAX_DEG | 1.5 | 0.1 to 4 degrees, capped at 0.5 with XeSS |
| LARP_FRAME_WARP_VFOV | 60 | 20 to 120 degrees |

XeSS receives the warped real image as HUD-less color before UI composition. Its depth, motion vectors and camera constants still describe the original image. Intel controls intermediate frames internally. Independent late correction of those frames is unavailable here. Other active FG paths, capture frames, stale input and unsupported source formats bypass the warp.

Rust Windows-target type checking used a temporary copy with the native allocator build skipped and pure Rust BLAKE3. Isolated math and simulated mode tests passed. DXC compiled and validated both plane shader stages in HLSL 2018 mode. The actual Windows runtime compiler, launcher build, driver, game and XeSS remain untested.
