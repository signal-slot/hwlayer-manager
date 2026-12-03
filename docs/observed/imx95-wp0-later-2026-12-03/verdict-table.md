# Output of scripts/wp0-later-summary.py for the 2026-12-03 i.MX95 run (main run, 21:04Z)

| scenario | harness verdict | camera verdict | notes |
|---|---|---|---|
| video-ui | PASS | FAIL | harness: 121 NV12 frames on overlay plane 51 under the ARGB UI on plane 59 (video-ui) |
| priority-hold | PASS | FAIL | refused frame seen (2); harness: priority layer kept on plane 59 over 120 frames and 119 application changes; 2 frames that could not keep it refused whole |
| producer-crash | FAIL | FAIL | producer killed (9); harness: stale buffer released 0 times after the fallback, expected once |
