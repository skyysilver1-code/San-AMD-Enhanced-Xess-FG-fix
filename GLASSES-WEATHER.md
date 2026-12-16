# Glasses and weather preset

The Test 2 portable package starts with FSR Native, TAA 0, XeSS 2x, controller Frame Warp and the existing weather repair enabled. Frame Warp uses 12 ms prediction and an 18% deadzone until changed in the launcher.

The player reported that glasses flicker improved in the comparison using TAA 0 with FSR Native. This release packages that setting. No eyewear shader or glass crash workaround was changed. Longer testing is ongoing.

Weather repair installs on supported game build 1.0.2.1. It can clear expired holds, release stale locks and correct the story season. It does not force rain. A successful startup message confirms installation. Natural weather changes still require gameplay verification.

## Fresh installation

Extract the ZIP into a new folder. Open SanLauncher.exe and select your own game data. The package includes a small settings.ini and launcher.cfg preset. It contains no saves or personal paths. Save progress in this folder stays separate.

## Updating an existing installation

Back up settings.ini and saves first and close the game and launcher. Preserve your existing settings and saves when copying binaries. In the launcher set Picture / Temporal Anti-Aliasing to 0 with FSR Native. Enable Dynamic Weather Fix through its switch if needed. The launcher backs up existing saves on first enable.

The preset files are examples for a new folder. Avoid replacing an existing settings.ini or launcher.cfg with them, since that would discard other preferences. Existing installations keep their previous values until you select the settings above.

## Verification

During gameplay, logs/frame-warp.log reports input samples, submitted warp draws and XeSS picture counts. data/play.log reports weather hook installation and any weather corrections. A startup weather message alone does not establish a natural weather transition. Frame generation pauses in some menus or loading screens.
