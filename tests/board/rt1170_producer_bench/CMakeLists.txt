# Full-redraw producer timing on the i.MX RT1170 Cortex-M7 (upstream Zephyr
# board mimxrt1170_evk, cm7 qualifier). C only: no engine library.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(rt1170_producer_bench LANGUAGES C)

target_sources(app PRIVATE src/main.c)

# -O2 instead of the image's -Os, for the two drawing loops (as
# tests/board/rt1170_mem_bench). memcpy is the libc's and is not affected.
set_source_files_properties(src/main.c PROPERTIES COMPILE_OPTIONS -O2)
