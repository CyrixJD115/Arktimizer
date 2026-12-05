# ASA-specific `ark.*` console variables (build 26821536 / Rel-1.97 / UE 5.8.3)

Source: UTF-16 string table of the shipping `ArkAscended.exe` (evidence grade **L**). Reproduce with:

```sh
strings -n 4 -e l ArkAscended.exe | grep -E '^ark\.[A-Za-z0-9_.]+$' | sort -u
```

**Caveats:** a name in the string table proves only that the cvar is compiled in. Help text was matched to
names by the *order of adjacent strings*, which is a heuristic: treat every "apparent meaning" below
as **unverified** until it is confirmed in-game (`<cvar> ?` prints help, `<cvar>` prints value).
Nothing here is documented by Studio Wildcard.

## Rendering / performance-relevant (curated)

| cvar | Apparent meaning (adjacent help string) | FO relevance |
|---|---|---|
| `ark.VertexCountScaling` | "Enables usage of vertex count scaling techniques to try to keep verts in use balanced towards a target vertex count" | ASA already has a dynamic geometry budget. FO could tune it per tier instead of fighting it. Experiment E-07. |
| `ark.DesiredVertexCount` | "Desired verts (in thousands)" | Target for the above. |
| `ark.VC_ViewDistanceModulation` | "Allowed r.ViewDistanceScale modulation (as percent of default)" | Bounds how far the system may cut view distance. |
| `ark.VC_LODDistanceModulation` | "Allowed foliage.LODDistanceScale modulation (as percent of default)" | Bounds how far the system may cut foliage LOD distance. |
| `ark.VC_InterpTime` | "Speed towards the target vertex count" | Smoothing; affects visible LOD "breathing". |
| `ark.VC`, `ark.VCDZ`, `ark.VC.FocusScale` | (no clear help text) | Related to the above; unknown. |
| `ark.settings.RateGPUMemory` | "Forced a GPU memory rating if >= 0" (probable) | Shows ASA rates GPU memory internally. A *force* override, so reading it probably returns the override (e.g. -1), not the detected rating. |
| `ark.settings.RateGPUPerf` | "Forced a GPU perf rating if >= 0 (force to 2 by default right now)" (probable) | Suggests the perf rating is currently forced, i.e. not detected. |
| `ark.settings.GPUMemory.Cutoff1` / `Cutoff2` | "Sets the minimum amount of VRAM for a high memory rating (default 11.5 GB)" / "… medium memory rating (default 7.5 GB" | ASA's own VRAM tiers appear to be roughly <7.5 GB / 7.5–11.5 GB / ≥11.5 GB. A 4 GB GPU falls in the lowest. |
| `ark.WorldSettingsViewDistanceMultiplier`, `ark.WorldSettingsProxyDistanceMultiplier` | (unclear) | Possible world view-distance lever. |
| `ark.NumMapParticlesToActivatePerFrame` | "Number of map actor fx systems to activate per frame when level streaming" (probable) | Streaming hitch smoothing. |
| `ark.RVTHeightPreload` (+ `.Radius`, `.Level`, `.OuterRadius`, `.OuterLevel`, `.IntervalFrames`, `.RescanInterval`) | "Keep the finest pages of world height runtime virtual textures requested around the camera…" | Runtime Virtual Texture residency; relevant to VT memory/pop-in. |
| `ark.VT.ForceContinuousUpdates.NumSeconds` / `.TravelRadius` | "Force continuous VT updates for these number of seconds when … TravelRadius kicks in" | VT pop-in after teleport/fast travel. |
| `ark.EnableBeginPlayHLODHacks` | "if true, runs ToggleHLODHack0/ToggleHLODHack1 from UWorld::BeginPlay." | HLOD behavior; do not touch without evidence. |
| `ark.ConvertGroundClutter` | "Takes each ground clutter layer actor in the world and converts them to landscape grass types" (probable; likely editor/dev command) | Not a runtime lever. |
| `ark.FoliagePhysicalInteractionDistanceScale`, `…QuantityLimitScale` | Foliage interaction (matches the menu's FoliageInteraction settings) | CPU/GPU cost of interactive foliage. |
| `ark.MaxActiveDestroyedMeshGeoCollectionCount`, `ark.MaxDestroyedMeshGeoCollectionsPerFrame` | Destruction geometry-collection limits | Combat/base-raid spikes. |
| `ark.PostProcessAnimBPLODThreshold`, `ark.DinoIKPerFrameTarget` | Animation cost limits | Scenario E (creature-heavy). CPU-side. |
| `ark.Nanite.VoxelizePreserveArea.BaseSlotSwap` / `.ModSlotSwap` | Nanite voxelization area preservation, base vs mod content | UE 5.8 Nanite voxel path; note that mod content is handled separately. |
| `ark.Mods.RejectModsCookedForPreviousEngineVersions` | "Rejects mods whose packages were cooked by an older engine version than this build" | **Risk R-03:** engine upgrades can invalidate FO until recooked. |
| `ark.ShowUI` | "Show Profile UI" (probable) | Possibly a built-in profiling UI. Experiment E-10. |
| `ark.DisableModGlobal` | (unclear) | Do not touch. |

## Full list of `ark.*` names found

```
ark.ActorChannelCloseFrameOffset
ark.APCVO
ark.AutonomousCorrectionThreshold
ark.BackgroundDownloader.CacheSizeMB
ark.BackgroundDownloader.DownloadSpeedKbps
ark.BackgroundDownloader.ForceOnXSS
ark.CachedFCanvas
ark.Camera.DebugCameraEffects
ark.CameraEffects.AlignMask
ark.Camera.EnableCameraEffects
ark.CharacterPreviewDisabled
ark.CinematicTimeSyncLogging
ark.Console.CharacterCreatePercentage
ark.ConvertGroundClutter
ark.CurseforgePlatformSpoof
ark.dd
ark.DesiredVertexCount
ark.DinoIdleFidgetAnimationsEnabled
ark.DinoIKPerFrameCooldown
ark.DinoIKPerFrameDebug
ark.DinoIKPerFrameTarget
ark.DinoRandomLookAtEnabled
ark.DisableAnimBlueprints
ark.DisableFluidSim
ark.DisableModGlobal
ark.DLCOwned
ark.DracoDebugFlightCorrections
ark.DracoFlightGraceSeconds
ark.DracoFlightLeashScale
ark.DracoTrustClientHighSpeedFlight
ark.DragonAttention.DebugDraw
ark.DragonAttention.Log
ark.DumpFX
ark.DumpObjectPropSizes
ark.DumpStasisInfo
ark.EditorPlayCinematic
ark.EnableBeginPlayHLODHacks
ark.EnableCachedDinoMelee
ark.enablemasswander
ark.EnablePathfollowingSpeedAdjustments
ark.EnablePlayerNetworkSmoothing
ark.EnableServerMovementCorrections
ark.EnableSnowManager
ark.EnableWanderTickThrottling
ark.Escort.DebugDraw
ark.FakeAudioInput
ark.FakeForceUpdateMods
ark.FakeGetPriceOfProduct
ark.FoliageGIDebugMode
ark.FoliagePhysicalInteractionDistanceScale
ark.FoliagePhysicalInteractionDistanceScale.MaxValue
ark.FoliagePhysicalInteractionQuantityLimitScale
ark.ForceSetDomeActorsVisibility
ark.ForceUIHandheld
ark.GamepadSpeakerHands
ark.getweaponclass
ark.HapticsOutput
ark.HugeSweepDetailsThreshold
ark.HugeSweepLogThreshold
ark.InitPrimalBugReporter
ark.listextracontent
ark.LoadJIRAConfigFromURL
ark.masssmooth.fasttau
ark.masssmooth.velcapmax
ark.MaxActiveDestroyedMeshGeoCollectionCount
ark.MaxDestroyedMeshGeoCollectionsPerFrame
ark.MaxEquippedItemRepliesPerTick
ark.MeleeCachedDistanceThreshold
ark.MinAvgVoicePCM
ark.MinClientMoveAutonomousDeltaTime
ark.MinIconSize
ark.Mods.RejectModsCookedForPreviousEngineVersions
ark.Nanite.VoxelizePreserveArea.BaseSlotSwap
ark.Nanite.VoxelizePreserveArea.ModSlotSwap
ark.navMesh.TileResolutionThresholdHigh
ark.NavMesh.TileResolutionThresholdLow
ark.NavMeshUpdateActiveTilesLogging
ark.NavMeshUpdateActiveTilesUsingParallelCode
ark.NoAsyncAssetLoading
ark.NumDormantReplicationsAllowedPerSecond
ark.NumMapParticlesToActivatePerFrame
ark.OnLoadResyncHibernation
ark.OpenSessionBrowserFromModPage
ark.OwningClientScalar
ark.PaceEquippedItemReplies
ark.pcc
ark.pdst
ark.pest
ark.pis
ark.pji
ark.PlayerHeatMapDebugDraw
ark.PlayerNetworkSmoothLocationTime
ark.PlayerNetworkSmoothRotationTime
ark.pmt
ark.PostProcessAnimBPLODThreshold
ark.postprocesschain
ark.prc
ark.PrimalItem.MaxCustomDataBytesPerEntry
ark.ps
ark.ptd
ark.ptl
ark.pts
ark.ReducedNumDormantReplicationsAllowedPerSecond
ark.ReplicationBaseStaggerFrameRate
ark.ReplicationMaximumStaggerBuckets
ark.ReplicationStaggerBucketOffset
ark.ReplicationStaggerBucketSize
ark.ResyncZoneVolumesWithHibernationManager
ark.RVTHeightPreload
ark.RVTHeightPreload.IntervalFrames
ark.RVTHeightPreload.Level
ark.RVTHeightPreload.OuterLevel
ark.RVTHeightPreload.OuterRadius
ark.RVTHeightPreload.Radius
ark.RVTHeightPreload.RescanInterval
ark.ServerFPSScalar
ark.ServerMetrics.HitchEventMinMs
ark.ServerMetrics.HitchThresholdMs
ark.ServerMetrics.IntervalSeconds
ark.ServerMetrics.MaxHitchEventsPerInterval
ark.settings.RateGPUMemory
ark.settings.RateGPUPerf
ark.settriggereffect
ark.Ship.AllowWeldingTick
ark.Ship.DecayTest
ark.Ship.ForcePhysicsActive
ark.Ship.RestrictWeldingTickToDedicatedServer
ark.ShooterStartupScreenText
ark.ShowUI
ark.SimProxyFallingSuppressionDistance
ark.SimulatedLocationInterpSpeed
ark.SimulatedRotationInterpSpeed
ark.SimulationScalar
ark.SpawnAt
ark.SuppressSoundLocationSubmix
ark.SuppressStreamingPauseMovieInGameplay
ark.TestCreateJIRABug
ark.TestStartNonDedicatedSession
ark.Undermesh.CullBackfaceSweeps
ark.UsePlatformDatas
ark.VC
ark.VCDZ
ark.VC.FocusScale
ark.VertexCountScaling
ark.VolumeBoxOptimization
ark.VT.ForceContinuousUpdates.NumSeconds
ark.VT.ForceContinuousUpdates.TravelRadius
ark.WildActivity.DebugDraw
ark.WildActivity.Log
ark.WildActivity.Stats
ark.WorldSettingsProxyDistanceMultiplier
ark.WorldSettingsViewDistanceMultiplier
ark.YawAdoptValidationSlack
ark.YawDisagreementSlackSeconds
ark.settings.GPUMemory.Cutoff1
ark.settings.GPUMemory.Cutoff2
ark.settings.RateGPUMemory
ark.settings.RateGPUPerf
ark.VC_InterpTime
ark.VC_LODDistanceModulation
ark.VC_ViewDistanceModulation
```
