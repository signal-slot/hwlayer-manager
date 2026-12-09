# map-symbol-provider

`map-symbol-provider.py [--basename|--full] MAPFILE SYMBOL...` reads a GNU ld
map file (`-Map`, for Zephyr `zephyr/zephyr.map`) and says which input object
supplies each symbol. Standard library only; run as `python3 -I`.

Serves checklist item C3 of [`docs/m3-05-evidence-checklist.md`](../docs/m3-05-evidence-checklist.md):
which input defines `__aeabi_memclr4` (compiler-builtins in the Rust
staticlib, libgcc, or the libc).

Output, per symbol:

```
SYMBOL <name>: <archive>(<member>) section <sec> addr <hex>
  pulled in by <object> (<symbol>)
  DUPLICATE <archive>(<member>) section <sec> addr <hex> (first definition wins)
SYMBOL <name>: not in map
```

- The definition comes from the "Linker script and memory map" section; the
  first one listed wins. Later ones are reported as `DUPLICATE`.
- `pulled in by` comes from "Archive member included to satisfy reference by
  file (symbol)"; it is absent for objects linked directly.
- `--basename` (default) strips directories so no host path reaches a report;
  `--full` keeps them. Exit 0 all found, 1 some not in map, 2 usage or read error.
- Limit: it reads only the map text. A symbol defined by a linker script
  `PROVIDE` or without an input section is reported as not in map.

Test: `sh scripts/map-symbol-provider.test.sh` (synthetic maps only, no firmware build).
