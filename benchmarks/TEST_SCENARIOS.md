# Benchmark Scenarios

All scenarios use **single-player** saves (no server variance), with weather and time fixed by admin commands recorded in each scenario's record.
Locations are proposed and must be confirmed during T-003. Fill in the `TBD` fields when the saves are created.

| ID | Name | Stresses | Proposed location | Capture | Expected bottleneck |
|---|---|---|---|---|---|
| A | Dense jungle | Foliage, grass, VSM foliage shadows, volumetric fog, texture streaming | The Island: southern jungle near the Green Obelisk region (TBD exact coordinates) | 60 s fixed view + 60 s walking route | GPU |
| B | Player base | Many structures, draw calls, hidden-primitive streaming, interior GI | Pre-built base in the benchmark save (≈1,000+ structure pieces; count documented with a save parser) | Fixed exterior view + interior walk | CPU and GPU (classify) |
| C | Open landscape | View distance, Nanite/voxel vistas, clouds, sky | The Island: high ground with a long sightline (TBD) | 60 s fixed view + slow pan | GPU |
| D | Water & reflections | Single-layer water, reflections, Lumen/SSR | Coastline with structures reflected (TBD) | 60 s fixed view at the waterline | GPU |
| E | Creature-heavy | Skeletal meshes, animation, AI, LOD | Herd area or a pen with ~50 tamed creatures in the save | 60 s fixed view | CPU-likely (classify) |

## Fixed conditions per scenario (record in each result)
- Save SHA-256, map, player coordinates, camera rotation (use admin `SetPlayerPos` / `ccc` output; record exact values).
- Time of day (`settimeofday`) and weather commands. Re-apply them before each run.
- Teleport-in test (pop-in): teleport to the scenario viewpoint, start a 10 s screenshot sequence, score sharpening time.

## Notes
- Admin commands are allowed in single-player for setup. They are not part of FO.
- Scenario B/E saves can be large. Store them outside git; record hash and location in the record.
