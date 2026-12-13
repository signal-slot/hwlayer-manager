# In-fence screen run, test board
Run observed 2026-12-11; portability evidence only.
FENCE-SOURCE sw_sync
A software timeline is not a producer.
VERDICT fence-hold PASS frame held
VERDICT fence-signal PASS frame shown after signal
VERDICT fence-error BLOCKED no fence source
VERDICT fence-badfd PASS rejected
VERDICT fence-timeout PASS timed out
The still is judged together with the harness log; a picture alone is not proof.
![held](in-fence-screen-b1-2026-12-11/held.jpg)
SCREEN-HELD FRAME-A observed 2026-12-11 held still matches frame A, log shows hold
SCREEN-SIGNALLED FRAME-B observed 2026-12-11 still shows frame B after signal
SCREEN-F4-late NOT-MEASURED not measured, no still taken
SCREEN-HELD FRAME-A observed 2026-12-11 again
