# Performance measurements

The project adds menus and rendering options. It does not aim to improve Horizon's performance. A native mod also changes the runtime used to launch the game. Compare the mod with an empty native host to isolate the extra cost of loading it on that runtime.

These are **historical development results**, recorded before the 1.0.0 UI and packaging changes. The [machine-readable data](benchmarks.csv) lists the executable hash, launcher source hash, route, frame counts, timing and resource usage. No historical result is a new measurement of the 1.0.0 archive.

## Terrain overhead

Each 30-second trial crossed 240 blocks, loaded chunks and rendered distant terrain. The two configurations used the same path. Within each configuration, the recorded settings matched across completed builds. The empty host and mod used the same native executable.

| Configuration | Stock FPS | Empty native host FPS | Host with mod FPS | Host vs stock | Mod vs host |
| --- | ---: | ---: | ---: | ---: | ---: |
| 3D layers off, no test packs | 1,811.01 | 1,569.42 | 1,548.89 | −13.34% | −1.31% |
| 3D layers and test packs on | unavailable | 1,511.91 | 1,326.17 | unavailable | −12.29% |

With the optional visuals off, the combined loss against stock was 14.47%. The two relative percentages use different denominators. The larger second-row loss includes rendering work. It cannot be attributed to the menu alone. The enabled stock run did not produce a complete timing log.

## Gameplay samples

Each 60-second pair used the same scene and route with 3D layers and animated textures enabled. These comparisons include both the native runtime and the mod. Terrain covered 480 blocks with active LOD tiles. The dense test had five players, mobs, block entities and smoke. The updates scene used a resource pack, animated textures, trapdoors and lamps.

| Scene | Build | Avg FPS | 1% low FPS | P95 ms | P99 ms | CPU % | GPU % | RAM MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Terrain | Stock | 1938.46 | 645.20 | 0.739 | 1.019 | 32.22 | 40.65 | 1431.0 |
| Terrain | Mod | 1447.77 | 439.89 | 1.044 | 1.602 | 33.52 | 33.05 | 1464.4 |
| Dense | Stock | 1761.64 | 725.05 | 0.725 | 1.005 | 6.60 | 20.53 | 560.1 |
| Dense | Mod | 1466.98 | 613.52 | 0.870 | 1.279 | 6.33 | 20.58 | 578.1 |
| Updates | Stock | 1825.23 | 738.11 | 0.620 | 0.838 | 20.60 | 19.25 | 644.6 |
| Updates | Mod | 1531.96 | 633.11 | 0.738 | 1.027 | 20.71 | 18.50 | 656.2 |

## Method and limits

Windows x64, NVIDIA GeForce RTX 4070 Ti, Vulkan, offscreen 1920 × 1080, resolution scale 100%, dynamic resolution off, 8-chunk view distance and 64-chunk LOD radius. Offscreen timings exclude normal desktop presentation. One run per condition leaves run-to-run variation unmeasured.

Average FPS divides frame count by elapsed time. The 1% low is 1000 divided by the mean duration in milliseconds of the slowest 1% of frames. Percentiles use nearest ranks. CPU is the client's time across all logical processors. GPU samples use the busiest Windows GPU engine for the client at each interval. RAM is the average process working set. The CSV includes peak memory.

The source fingerprint in the CSV is Horizon's internal source identifier. The release download has its own SHA-256 checksum.
