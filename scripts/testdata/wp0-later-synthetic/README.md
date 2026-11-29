# wp0-later-synthetic test data (2026-11-29)

Expectation files for `scripts/wp0-later-synthetic.test.sh`, judged by
`scripts/camera-check.py` against pictures drawn by
`scripts/wp0-later-synthetic.py`. Synthetic; no camera capture, no board data.
Pictures are drawn at test time and not stored.

- `video-ui.json`: video rectangle under the ARGB UI band and patch.
- `priority-hold.json`: first picture, then `--compare` picture (application
  rectangle moved, priority rectangle fixed).
- `producer-crash-stale.json`: stale last frame kept, then recovered frame.
- `producer-crash-fallback.json`: grey fallback, then recovered frame.
