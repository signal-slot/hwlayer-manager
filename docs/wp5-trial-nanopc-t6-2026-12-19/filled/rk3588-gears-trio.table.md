scene: rk3588-gears-trio
output: 81 1920x1080
caps origin: observed 2026-12-13 fresh probe of the NanoPC-T6 (fixtures/rk3588-nanopc-t6-2026-12-13.probe.txt) at commit 2629a62; scaling/max_source/zpos_now read from rk3588-backend-design.md
advice: planner only, composition allowed

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|
| es2gears | not recorded | plane 57 (zpos 0) | - | yes (observed) |
| eglgears | not recorded | plane 63 (zpos 1) | - | yes (observed) |
| egltri | not recorded | plane 69 (zpos 2) | - | yes (observed) |

promoted: 3 of 3 views on planes
compose run: none
candidates: 1
timing: not measured
