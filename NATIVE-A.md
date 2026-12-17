# Native A texture test

This optional Windows runtime builds from Frame Warp Test 2. Keep the original launcher, runtime, cache marker, driver, DLLs, shader replacements and saved settings. The Actions artifact contains only a test executable, revision and SHA-256. It is unsigned. Use the matching 1.5.4 dependency set.

For a single session, LARP_NATIVE_A=16 uses both console LOD bias inputs and raises eligible anisotropic texture filters to 16x. The 8 setting chooses an 8x floor. The bias setting enables only the second bias input. An unset or unknown value keeps the original sampling. The filtering floor excludes comparison and min/max reduction modes. Immediate samplers and shader translation stay unchanged.

LARP_TEXTURE_DISTANCE=1.5 selects the existing texture distance option for one run. It can increase memory use and streaming work. Leave it unset for the saved value. The Test A settings LARP_TEXTURE_PRECREATE=1 and LARP_TEXHEAP_FAST_SEARCH=1 are independent. Retain the previous controller, Native AA, TAA 0, weather and XeSS 2x options. The changes target ground texture detail. No claim is made about reflection noise, ray tracing or FPS.

Compare the same driving route, stationary ground and panning shots with the original settings. Check frame gaps, VRAM use, shimmer and texture loading. Close the session and use the original launcher to go back.

Design references include VIctory Bogdy v2.5.0 dynamic sampler handling and the secondary console LOD work credited to vodka PR 1578 and larp b43e9f4e. This implementation is written for the existing San sampler. No external binaries or new dependencies are included.
