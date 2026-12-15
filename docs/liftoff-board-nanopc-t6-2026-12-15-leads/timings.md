# Timings of frames 14-16 and 34, 2026-12-15 leads session

Observed (nanopc-t6, 2026-12-15). libliftoff `apply` in ms and final `TEST_ONLY` in us, one sample per frame and run, from each run's `liftoff.out`; board UTC, uptime (h:mm), boot-id prefix and the driver_real build commit from `before.txt`. Made by `timings.py`.

## Table 1: every runner run of this session, in run order

| run | board UTC | uptime | boot | driver build | apply 14 | 15 | 16 | 34 | test 14 | 15 | 16 | 34 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| modeset | 11:43:10 | 9:49 | eb15071d9da4 | 77d73e521b29 | 0.246 | 0.370 | 0.536 | 0.096 | 12.8 | 12.5 | 12.2 | 13.4 |
| modeset+comp | 11:43:19 | 9:49 | eb15071d9da4 | 77d73e521b29 | 2.088 | 5.112 | 10.859 | 0.211 | 6.7 | 6.4 | 6.4 | 6.7 |
| plain-1 | 11:44:09 | 9:49 | eb15071d9da4 | 77d73e521b29 | 0.250 | 0.367 | 0.537 | 0.092 | 12.8 | 12.2 | 12.2 | 12.8 |
| plain-2 | 11:44:17 | 9:50 | eb15071d9da4 | 77d73e521b29 | 0.668 | 0.367 | 0.537 | 0.091 | 35.9 | 12.5 | 12.2 | 12.5 |
| plain-3 | 11:44:27 | 9:50 | eb15071d9da4 | 77d73e521b29 | 0.860 | 1.332 | 0.537 | 0.092 | 47.8 | 45.8 | 12.2 | 12.8 |
| plain-4 | 11:44:36 | 9:50 | eb15071d9da4 | 77d73e521b29 | 0.864 | 1.416 | 0.544 | 0.423 | 46.7 | 47.5 | 12.5 | 72.9 |
| plain-cd0ec411-1 | 11:46:00 | 9:51 | eb15071d9da4 | cd0ec411a73d | 0.244 | 0.371 | 0.530 | 0.218 | 12.5 | 12.2 | 12.2 | 35.3 |
| plain-cd0ec411-2 | 11:46:09 | 9:51 | eb15071d9da4 | cd0ec411a73d | 0.241 | 0.360 | 0.530 | 0.091 | 12.2 | 12.2 | 12.0 | 12.2 |
| plain-cd0ec411-3 | 11:46:18 | 9:52 | eb15071d9da4 | cd0ec411a73d | 0.834 | 1.284 | 0.531 | 0.420 | 45.8 | 44.6 | 12.2 | 69.7 |
| plain-5 | 11:46:26 | 9:52 | eb15071d9da4 | 77d73e521b29 | 0.891 | 0.454 | 0.537 | 0.093 | 48.4 | 12.8 | 12.5 | 12.5 |
| plain-6 | 11:46:35 | 9:52 | eb15071d9da4 | 77d73e521b29 | 0.245 | 0.370 | 0.539 | 0.092 | 12.5 | 12.2 | 12.5 | 12.8 |

## Table 2: plain-run medians of `apply` (ms) by build, same boot

| group | n | 14 | 15 | 16 | 34 | 14 min-max | 15 min-max | 16 min-max |
|---|---|---|---|---|---|---|---|---|
| 2026-12-15 page, 06:31-06:32Z, up 4:36-4:38, build cd0ec411a73d | 8 | 1.697 | 4.631 | 11.158 | 0.142 | 1.641-6.118 | 4.596-21.675 | 10.887-60.818 |
| this session, 11:44-11:46Z, up 9:49-9:52, build 77d73e521b29 | 6 | 0.764 | 0.412 | 0.537 | 0.092 | 0.245-0.891 | 0.367-1.416 | 0.537-0.544 |
| this session, 11:44-11:46Z, up 9:49-9:52, build cd0ec411a73d | 3 | 0.244 | 0.371 | 0.530 | 0.218 | 0.241-0.834 | 0.360-1.284 | 0.530-0.531 |
