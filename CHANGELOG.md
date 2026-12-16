# Changelog

Changes of this fork (`san7712/San-AMD-Enhanced`, upstream `llama-spec/larp-amd-enhanced` / `iceboerg00/larp-amd`) on top of [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [1.5.4 Frame Warp Test 2] - 2026-12-15

### Added
- Merge the tested controller and native mouse Frame Warp implementation into xess-fg-fix, with XeSS compatibility and diagnostic counters.
- Include a portable picture preset using FSR Native, TAA 0, XeSS 2x and weather_fix on. The player reported improved eyewear rendering with TAA 0. Longer testing continues.
- Preserve the existing weather hook and glass crash workaround. Weather transitions remain unverified.
- Publish a separate unsigned prerelease through Windows GitHub Actions with pinned dependency checksums.

## [1.5.4] - 2026-12-13

### Added
- **Aim Stutter Reduction** in SanLauncher under Display & Performance. It enables the five Test 2 texture upload and allocation settings by default on game launch and cache warmup. To return to the previous launcher behavior, turn the switch off and relaunch.
- The launcher sets `LARP_UPLOAD_ARENA_SHARED`, `LARP_UPLOAD_ARENA_AHEAD`, `LARP_HEAP_GROW_ONE`, `LARP_UPLOAD_HEAP_RETAIN`, `LARP_TEXTURE_ALLOC_INFO_CACHE` to 1 only when each variable is unset. Existing environment overrides take priority. Frame generation, game timing and the mip cache budget remain unchanged.

## [1.5.0] - 2026-12-12

### Fixed
- **GPU device removed with XeSS frame generation (page fault at freed memory).** The crash reports showed every list of ours finished and only Intel's next lists waiting: the fault came from XeSS's own work reading a frame input that had already been freed. The depth and motion-vector copies and the HUD-less picture given to XeSS were held only until the present's copy list had run, while Intel's swap chain still reads them on its own queues afterwards (at that present and while it paces the generated pictures). They are now kept referenced for six presents after the frame that tagged them.

### Changed
- The FSR 3.1 upscaler with XeSS FG from 1.4.9 is undone (it did not stop the crash): RX 7000 cards are back on FSR 4 with every frame generator. A `LARP_FSR_VERSION` set by the user still wins.

## [1.4.9] - 2026-12-12

### Fixed
- **GPU device removed with XeSS frame generation on RX 7000.** Every session on an RX 7900 GRE that crashed this way ran XeSS frame generation together with the FSR 4.1.2 (INT8) upscaler, and none crashed without XeSS FG. OptiScaler testers report the same pairing (Intel XeFG with the FSR 4.1 INT8 upscaler) as conflicting. With Frame Gen set to `xess`, the launcher now runs the upscaler on FSR 3.1 on RX 7000 cards; FSR 4 stays for FSR or DLSS frame generation. A `LARP_FSR_VERSION` set by the user still wins.

## [1.4.7] - 2026-12-12

### Fixed
- **GPU device removed (page fault) a few minutes into play.** Both device removals on an RX 7900 GRE came after 1.3.3, and the second with asynchronous residency already off. The rest of 1.3.3's second aim-stutter pass (port of iPixzl/larp `pr/texture-residency-hitch`, tested by its author on NVIDIA only, partly hand-ported to this fork's older heap code) changes when upload memory and textures are made, kept and let go, and is now **opt-in**: `LARP_TEXTURE_PRECREATE`, `LARP_TEXTURE_ALLOC_INFO_CACHE`, `LARP_TEXHEAP_FAST_SEARCH`, `LARP_MIPS_READ_POOL`, `LARP_UPLOAD_ARENA_SHARED`, `LARP_UPLOAD_ARENA_AHEAD`, `LARP_HEAP_GROW_ONE`, `LARP_UPLOAD_HEAP_RETAIN` (set to `1`). Upload memory and texture creation work as in 1.3.1 again. The uploaded-copy placement (larpcity/larp#5119, merged upstream) stays on.

## [1.4.5] - 2026-12-12

### Fixed
- **Every update recompiled all shaders and pipelines.** The launcher stamped the cache with a hash of the whole `larp.exe` and cleared `cache\shaders` and `cache\pipelines` whenever it changed, so any update, even one that changes no shader code, recompiled everything. Releases now carry `bin\cache_key.txt`, a digest of only the sources that decide what those caches hold (the shader translator, the pipeline and root-signature code, the replacement shaders), and the launcher clears the caches only when that key changes. An existing cache stamped by an older launcher is adopted, not cleared. larp still re-checks its pipeline blobs against the driver and GPU, and keys its translations on the translator's sources.

## [1.4.4] - 2026-12-12

### Added
- **Disable Vehicle Camera Auto-Center** (Launcher -> Settings -> Gameplay & Input, `LARP_VEHICLE_NO_AUTOCENTER=1`): while driving, the camera keeps the angle you give it relative to the vehicle and turns with it, instead of drifting back behind. The recenter button still swings it behind.

### Changed
- **Recenter button:** pressed while another D-pad direction is held (a D-pad combo, such as tracking a mission), it does not recenter and the game gets it.
- **Swap R1 / R2 When Armed:** off while L1 is held or the weapon / item wheel shows.

## [1.4.3] - 2026-12-12

### Fixed
- **Vehicle camera recenter turned the camera north.** The auto-center's heading is a world heading (0 = north), not one relative to the vehicle. A press now swings the camera to the vehicle's own heading (found from the vehicle's rotation matrix), the short way round, and follows the vehicle if it turns during the swing. Each press logs the vehicle heading and where its matrix was found; when it cannot find it, it logs the vehicle's first bytes instead and leaves the camera alone.

### Added
- **Swap R1 / R2 When Armed** (Launcher -> Settings -> Gameplay & Input, `LARP_SWAP_SHOULDERS_ARMED=1`): on the controller, R1 (RB) and R2 (RT) trade places while you hold a weapon on foot. Unarmed, in a vehicle and in menus nothing changes. The weapon read is larp's (`vehicle.rs`).

## [1.4.1] - 2026-12-12

### Added
- **Vehicle camera recenter on a button.** Launcher -> Settings -> Gameplay & Input: *Vehicle Camera Recenter* (on/off), *Recenter Button (Controller)*, *Recenter Key (Keyboard)* and *Recenter Speed* (0.2 to 0.7 s, 0.3 s by default). In a vehicle, a press swings the follow camera back behind the vehicle along an eased curve, then the game's own camera carries on. The bound button or key is kept from the game only while you are in a vehicle. Env: `LARP_VEHICLE_RECENTER=1`, `LARP_RECENTER_PAD`, `LARP_RECENTER_KEY`, `LARP_RECENTER_MS`. Build 1.0.2.1 only; the hook and the vehicle-seat read are larp's `vehicle.rs` auto-center work (larpcity/larp, from Darner). Each press logs the camera's starting heading and pitch to `play.log`.

## [1.4.0] - 2026-12-12

### Changed
- **Launcher updater no longer uses PowerShell.** Windows Defender flagged the 1.3.9 launcher as `Behavior:Win32/DefenseEvasion.A!ml`; its portable updater ran a temporary script through `powershell.exe -ExecutionPolicy Bypass -WindowStyle Hidden`. The new launcher now applies a portable update itself (`--apply-update`): it waits for the old launcher to exit, copies the files in, starts the installed launcher, and removes the extracted update. No script is written or run.
- The launcher's file properties now carry a description, company and copyright, and its file version matches the release.

## [1.3.9] - 2026-12-12

### Added
- **XeSS frame generation as a menu choice.** Frame generator (F10 and the launcher's Frame Gen) now offers `xess` beside `dlss` and `fsr`. With frame generation on (2x to 4x), larp makes Intel's swap chain at the start and finds `libxess_fg.dll`/`libxell.dll` in `bin\xess` by itself (`LARP_XESS_PATH` still overrides). Choosing `dlss` or `fsr` now keeps XeSS off even if a `LARP_XESS_FG` environment variable is set; that variable counts only when no generator is chosen. A change to or from XeSS counts from the next start.
- **play.log:** larp now writes its log to `data\play.log` (new each run) as well as the console.

### Fixed
- **GPU device removed (page fault on the copy queue) in fights.** Asynchronous texture residency from 1.3.3 (new read-only textures created not resident, made resident by the paging queue) is now opt-in (`LARP_ASYNC_RESIDENT=1`). It was tested upstream on NVIDIA only, and on an RX 7900 GRE it was on when the device was removed by a page fault with no list on the copy queue, the queue that uploads into those textures. Textures are made resident at creation again, as before 1.3.3. The 1.3.7 freeze fix holds: no stall was recorded in that session.

## [1.3.7] - 2026-12-12

### Fixed
- **Freeze then crash in gunfights and police chases** (20 s with no frame, then the title's watchdog crash at `+0x23cf683`). The stacks 1.3.5 captured show a deadlock among the title's render tasks: eight title threads wait in its lock code at `0x4d9f49c` (under `0x4d9f200 -> 0x4d9f3c0`), reached through `subrender::lpt_exec_task`, with the main thread waiting behind them. This fork patched exactly that code by default with experiments upstream larp does not have. They are now **opt-in**:
  - `LARP_RAGE_OPT=1`: rage_opt (div4 patch of `0x4d9f200`, which skips its call to `0x4d9f3c0`; CAS->lock add on the title's `±0x4000000` loops; per-thread PSO cache over the title's RW lock; fast tanf; AVX2 scan).
  - Subrender task-queue experiments: `LARP_SUBRENDER_LPT`, `LARP_LPT_DYNAMIC_POP`, `LARP_LPT_HOIST_DEP`, `LARP_LIGHTING_BOOST`, `LARP_LIGHTING_SPLIT`, `LARP_P11_SPLIT`, `LARP_RT_PHASE_BOOST`. With none set, no hook is placed in the title's task queue. The eight recording threads stay, as upstream.

## [1.3.5] - 2026-12-12

### Fixed
- **Loader lock:** a panic inside a DLL load no longer leaves the loader lock held, which made every later DLL load wait forever (port of larpcity/larp 2b22ff2).

### Changed
- **Freeze diagnostics:** when no frame begins for 20 s (`LARP_STALL_S`), every thread's stack is now taken at once (it was taken at 60 s, after the game's hang watchdog had already ended it) and appended to `data\stalls.log` as well as the console. The build also keeps `larp.pdb` as a separate workflow artifact so those stacks can be read.

## [1.3.3] - 2026-12-12

### Fixed
- **Aim (ADS) / phone hitch, second pass** (port of iPixzl/larp `pr/texture-residency-hitch`, larpcity/larp#3919). Each part has its own switch, default on; set it to `0` to turn it off:
  - New read-only textures are made resident by the paging queue instead of blocking 100-145 ms on the game's threads (`LARP_ASYNC_RESIDENT`). Every queue submission waits for pending residency.
  - Placed textures are made ahead, off the flip thread (`LARP_TEXTURE_PRECREATE`); their allocation info is asked once (`LARP_TEXTURE_ALLOC_INFO_CACHE`); the heap search skips heaps that can't fit (`LARP_TEXHEAP_FAST_SEARCH`); mip read buffers are pooled (`LARP_MIPS_READ_POOL`).
  - Texture-upload arenas: one made at a time, spares kept, the next asked for earlier (`LARP_UPLOAD_ARENA_SHARED`, `LARP_UPLOAD_ARENA_AHEAD`).
  - Placed-buffer heaps: one created per kind at a time (`LARP_HEAP_GROW_ONE`); up to 4 empty upload heaps kept (`LARP_UPLOAD_HEAP_RETAIN`).

## [1.3.1] - 2026-12-12

### Fixed
- **Aim (ADS) / phone hitch:** buffer objects' uploaded copies are now pieces of the layer's card heaps instead of a committed buffer each (port of larpcity/larp#5119, from larpcity/larp#3919). A streaming burst at an aim transition no longer makes thousands of kernel allocations on the recording thread. `LARP_UPLOADED_PLACED=0` turns it off.

## [1.1.0] - 2026-12-12

### Added
- **Fat LTO + PGO `x86-64-v3` Runtime Build:** Compiled `larp.exe` with Fat LTO, Profile-Guided Optimization (PGO), and `x86-64-v3` (AVX2/FMA/BMI2) codegen for higher 1% lows and lower CPU frame times.
- **Wave 1–4A CPU Optimizations & AVX2/BMI2 BCPack Decoder:** Broad host-side hot-path reductions across command-list recording, view mirroring, copy batching, release-held reaping, and SIMD-accelerated BCPack texture decompression.
- **Dynamic VRAM Governor (Stages 1–2):** Automatic VRAM pressure shedding (`LARP_DYNAMIC_VRAM`) with dynamic `LARP_KEPT_MIPS_MB` ceilings (`128..256 MiB` on `<11 GiB` VRAM, `128..512 MiB` on `>=11 GiB` VRAM) and reaper byte-budget accounting fixes.
- **Ray Tracing Toggle (`LARP_HW_RT`):** Direct Play-tab and environment switch to enable or disable hardware ray tracing cleanly.
- **Skip Intro Videos (`-skipToIIS`):** One-click toggle in Play and Settings to bypass opening intro sequences.
- **Fail-Closed SHA-256 Auto-Updater:** In-app GitHub Releases updater that cross-checks `SHA256SUMS.txt` and release asset digests (failing closed on mismatch), blocks launches/warmups during install, and re-verifies no active `larp.exe` or warmup session before handoff.
- **Flagship Dark/Light UI Overhaul & Multi-GPU Presets:** Redesigned `SanLauncher.exe` with `System / Dark / Light` themes + native Windows 10/11 titlebar sync, `Play GTA VI` hero layout, `Apply Recommended` multi-GPU auto-presets (RDNA 4 / RDNA 3 / RDNA 2 / Intel Arc / NVIDIA), collapsible `Advanced Engine Tuning`, `Smart Crash Log Reader`, and in-game HDR10 calibration guidance.
- **Intel Arc Guardrail:** Automatically sets `LARP_NATIVE_WAVE32=0` on Intel Arc GPUs to prevent shader GRF register spilling.
- **Bespoke Obsidian-Crimson Multi-Res Icon:** Embedded multi-resolution `app.ico` across `SanLauncher.exe` and `Setup.exe` with proper `1.1.0.0` assembly version metadata.

### Changed
- **Even Frame Pacing Default ON:** `LARP_EVEN_PACING` now defaults to `1` for steadier frame delivery and smoother FSR Frame Generation pacing.
- **Shader Warmup Parity:** `ToggleShaderWarmup()` now forwards `LARP_BVH_FENCES` and `LARP_TITLE_WATCHDOG` identically to `LaunchGame()` so shader cache keys never mismatch.

### Fixed
- **Order #3 AMD Hang Fix:** Resolved AMD GPU hang/device-removed stability regression under Windows D3D12.
- **Reaper Byte-Budget Accounting:** Fixed VRAM reaper byte-budget tracking under sustained streaming pressure.

## [2026.12.06-amd-4.3-test1] – 2026-12-06 (pre-release)

Test build for AMD Radeon RX 6000 (RDNA 2), on top of 2026.12.05-amd-4.2. Shader recompile: yes.

### Fixed
- RX 6000: the AMD crash fix (`heap_first_lane`) only in pixel shaders; in compute shaders the first
  thread's texture index went to every thread (crashes with damage effects and in cutscenes, #13;
  probably the green water and lights) (5d7f95f).
- RX 6000: compute 3e28ebd6128bd351 (first-cutscene crash) has its heap indices marked non-uniform,
  on by default on RX 6000; `LARP_HEAP_NONUNIFORM` / `heap_nonuniform` to change the list (39da78c).
- A second descriptor heap keeps its table until the GPU has run the list (22dd01b, from
  gamingwithhomie/larp a3eef66).
- Unfilled indirect draw and mesh records run empty; direct mesh dispatches are capped (e670613,
  from gamingwithhomie/larp 037e2b7).
- Boat mission: no hang after the binoculars scene (a128ae1, from gamingwithhomie/larp PR #103).
- Pipeline wait no longer drops one-time colour-table and skin draws (fea84bb, from
  gamingwithhomie/larp c048b3a, #335).
- The device-removed data is logged before a crash stops the game (464871e).

### Added
- First-person view: F7 or the F10 menu (1337ebc, from gamingwithhomie/larp PR #86).
- F10 menu: mouse and keyboard (Darner) on and off (464871e).
- Frame generation without the HUD in the generated frames (d2a20de, from gamingwithhomie/larp
  PR #84); off by default in the package (`fg_hudless`) after a crash report (#56).
- `LARP_DSP_GAIN` and `LARP_DSP_CONVOLVE=0` against crackling sound (e49298a).
- Package: launcher options Pipeline wait, CPU cores, Shader compile threads; `options.ini` keys
  `pipeline_wait`, `cpu_cores`, `compile_threads`, `heap_nonuniform`, `fg_hudless`, `leave_out`.

## [2026.12.05-amd-4.2] – 2026-12-05

Back to the base that worked: **2026.12.05-amd-3 with the RX 6000 fix of test build 3**. amd-4 and
amd-4.1 (upstream v1.1.0 merged) left characters drawn as their hair alone for some players and are
withdrawn; their changes come back one at a time once that is found. Built on gamingwithhomie/larp
v1.0.10.

### Fixed
- **AMD Radeon RX 6000 (RDNA 2) crash** ("device removed", exit -2005270523) a few seconds after
  entering the world: descriptor heap indices are read as one value for the wave before their handle
  is made (`heap_first_lane`, `LARP_HEAP_FIRST_LANE`). On by default on RX 6000 (AMD cards without
  byte offset views); `on` in `options.ini` (or the launcher) also on other AMD cards, which helped an
  RX 9000 that crashed at the gun shop. Found and measured on an RX 6750 XT by a tester.

### Added
- **Launcher** (`launcher.cmd`): a window to pick the console, frame rate, the AMD crash fix, mouse and
  keyboard, shader wave width, FSR frame generation version and GPU crash data, then start the game;
  it can also zip the logs for a bug report. Everything is kept in `options.ini`.
- `logs\system.log` at each start: graphics card and driver, CPU, RAM, Windows (no user names).
- `mesh_counts = exact` (`LARP_MESH_COUNTS`), a test switch ported from Darner; off, it did not fix
  the RX 6000 crash.

## [2026.12.05-amd-3] – 2026-12-05

Same `larp.exe` as 2026.12.05-amd-2; the package changes.

### Added
- **`gpu_debug = on`** in `options.ini` (`LARP_D3D12_DRED=1`): for each list of commands the runtime
  keeps how far the card came and the shader programs it ran, so a crash ("device removed",
  "device hung") names them in `logs\play.log` instead of "no breadcrumbs". Costs some speed;
  turn it on only to send a log of a crash. Off by default.

## [2026.12.05-amd-2] – 2026-12-05

Based on gamingwithhomie/larp up to **v1.0.10**.

### Added
- **Darner mouse and keyboard** as an option (`darner_mouse = on` in `options.ini`, or `LARP_MNK=1`):
  the mouse turns the camera 1:1 instead of emulating the right stick; mouse buttons follow the seat
  (on foot, driving, flying). Click into the window to capture the mouse, **F6** lets it go and takes it
  back, **[** and **]** change the sensitivity. Off by default; when on, the built-in mouse and keyboard
  is not used. Port by IndianStalker of Darner's code (GPL-3.0).
- **`bindings.ini`** beside `series-x.cmd` is read for the Darner keys without a switch
  (`LARP_MNK_BINDINGS` still wins). The package ships one with Darner's defaults.
- **Borderless fullscreen** in the F10 menu (on/off, takes effect at once, `LARP_BORDERLESS`).
  Alt+Enter still switches.
- **FSR frame generation version** can be pinned: `fsr_fg_version = 3.1 | 4.0` in `options.ini`
  (`LARP_FSR_FG_VERSION`). A pin the runtime refuses falls back to its own pick.
- **`LARP_FSR_VERSION=3`** pins the FSR upscaler to 3.1.6 (from gamingwithhomie's `amd-test`).
- `options.ini`: `wave_lanes`, `darner_mouse`, `fsr_fg_version`.
- The pipeline progress panel says that you can continue once the pipelines are compiled.

### Changed
- **English is the default language.** The OS language only when asked for (`LARP_LANGUAGE=auto`);
  any language can still be picked in F10.
- Merged gamingwithhomie/larp v1.0.7 to v1.0.10: water surface mosaic fix, letterbox/pillarbox on
  16:10, 21:9 and 32:9 monitors, faster pipeline prewarm, indexed DirectStorage checks, phone call
  audio, custom resolution fix, 7 UI languages, smoother built-in mouse look, stable shader cache keys
  across line endings.

### Fixed (AMD Radeon)
- **Faces and water:** compute programs that a card with 64-lane waves refused to translate (they were
  dropped, 14 dispatches per frame) are now tried without their early-outs and skips, and, if still
  refused, translated with the forms for 32-lane waves that are tested on NVIDIA. Every program that
  translated before stays as it was.
- Four replacement shaders made for 32-lane waves declare `WaveSize(32)`, so an AMD card runs them as
  NVIDIA does.
- **BVH builder atomic UAV fences** on AMD (`LARP_BVH_FENCES=0|1` overrides; from gamingwithhomie's
  `amd-test`, a port of VIctory-Belobug-AMD / Darner).

### Notes
- Use the **complete ZIP**: `bin\larp.exe` belongs to the `bin\shader-replace` of the same package.
- The first start translates every shader once (20 to 30 minutes).
- Known: with frame generation on as a Series X, the HUD wobbles (it goes through the interpolation);
  as a Series S it does not.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.

## [2026.12.05-amd-fix] – 2026-12-05

Based on gamingwithhomie/larp `1c2a608` with its changes up to `d5656ef3`.

### Fixed (AMD Radeon)
- **Black picture:** the descriptor heap is 1,000,000 views on every card, as on NVIDIA. On AMD it was
  2,097,152, while the replacement shaders have the slots of a 1,000,000-view heap built in (the null
  slots 606,782 and 999,999 and the heap view at 606,783): lighting and ray-traced shadows read other
  views and the picture came out black. `LARP_VIEW_HEAP=uncapped` keeps the larger heap.

### Added
- `LARP_HOST_MAX_WAVE` (32 or 64): the wave width the shader translator assumes; the card's widest by
  default.

### Notes
- The first start translates every shader once.
- Tested on an AMD Radeon RX 7800 XT (RDNA 3) with ray tracing on.
