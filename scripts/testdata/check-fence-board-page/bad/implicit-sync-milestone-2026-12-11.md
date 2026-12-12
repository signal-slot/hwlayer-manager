# Implicit-sync run, test board
Run observed 2026-12-11; portability evidence only.
FENCE-SOURCE sw_sync
A software timeline is not a producer.
VERDICT implicit-hold PASS flip waited for the write fence
VERDICT implicit-override PASS explicit IN_FENCE_FD won
M3 verified.
