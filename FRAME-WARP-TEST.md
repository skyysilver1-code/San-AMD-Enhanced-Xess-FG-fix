# San 1.5.4 with experimental Frame Warp, Test 2

Keep this folder separate from your main installation. Run SanLauncher.exe from this folder. The title bar should say “San 1.5.4 | Frame Warp Test 2”. The first launch may take longer because it builds a separate cache.

## Play test

The portable archive contains no saves or game files. It includes the picture preset described in GLASSES-WEATHER.md. For a clean extraction, select your existing game folder in Setup and use the settings below.

- Set Input Mode to Controller or Auto Detect.
- Under Frame Gen choose xess and 2x. Keep FSR upscaling active. Intel generation uses the libraries in bin\xess unless LARP_XESS_PATH selects another folder.
- Enable Frame Warp, Frame Warp controller and Allow Frame Warp with XeSS FG. Begin with 12 ms and 18% deadzone. Match Y inversion to your camera.
- Start with 12 ms prediction. Try 16 ms for more lead or 8 ms if stops feel abrupt. The launcher offers 4 to 20 ms.
- Restart after changing generators. Load into the world and pan with the right stick for 20–30 seconds. Reverse direction, release and aim. Check for a stable HUD, trails or jitter.

## Read the latest run

Open logs\frame-warp.log. The previous run is saved as logs\frame-warp-previous.log. Both are included by bin\larp.exe zip-logs. The separate data\play.log contains general runtime information and can contain private paths.

- Moving polls count stick movement past the deadzone. If they stay at zero, check no_pad, unfocused, menu and trainer. Look for the detected device in data\play.log.
- Camera and fallback samples count nonzero controller predictions. Mouse samples take priority. The submitted count is recorded after the draw list was sent to the GPU. It does not measure latency or prove that every image was displayed.
- During a steady pan, look for camera_samples or fallback_samples and submitted above zero in the same interval. Check intel=true and the separate Intel picture meter for roughly two pictures per present. Loading screens and menus often have no inputs.
- If submitted stays zero, check stale, no_motion, internal_bypass, fsr_proxy, denied_srv, unsupported_format and pipeline_unavailable. Use the generator error in the log if Intel fails to start.
- To isolate a failure, test Warp alone with generation Off, then XeSS 2x with Warp disabled, then both. Compare the same scene. FSR frame generation bypasses Warp. FSR upscaling works independently.

Warp estimates rotation on real frames. XeSS controls generated frames. The 12 ms setting is a prediction horizon. The Intel rotation limit is 0.5 degrees. Disable Warp if the camera or HUD looks wrong.

## Build details

Base source 1bc559cb5ed221c853783a07a6dac418e21ffb6d (San 1.5.4). Controller, mouse and plane shader changes adapted from b40275b07f9045b5bf7f88ff460380532f442741. This unsigned test build preserves 1.5.4's pre-HUD XeSS tagging and retained input resources, camera and shoulder controls, aim-stutter profile and logging. Explicit XeSS requests no longer silently fall back to internal FG. Launcher choices take precedence over inherited generator requests. Each diagnostic log is limited to about 2 MiB. Direct command line runs need LARP_LOG=info and LARP_FRAME_WARP_LOG set to a writable file to obtain this additional log.

Build-FrameWarp.ps1 builds the runtime and WPF launcher with Windows x64 C++ tooling, Rust and DXC. Local verification used Rust 1.100.1 with the locked dependencies. Stage the output in a separate portable 1.5.4 copy. The standard release workflow targets the original project.

Local checks covered compilation, launcher persistence and process flags, isolated prediction and simulated backend tests, DLL exports, DXC shader validation and diagnostic log bundling. In one local gameplay test, the runtime submitted controller warp draws while XeSS reported two pictures per present. Input latency has not been measured. The release is a separate Windows CI build.
