# Synthetic data

Everything under `session/` is SYNTHETIC: made up for
`scripts/am62p-observed-fill.test.sh`, not from a board. Values such as
"Synthetic Board" and the kernel string are invented. Values that the script
must drop (addresses, host names, serial numbers, tty paths) are not stored
here; the test builds them at run time.
