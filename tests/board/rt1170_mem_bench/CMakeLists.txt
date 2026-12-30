# Plain memory cost on the i.MX RT1170 Cortex-M7 (upstream Zephyr board
# mimxrt1170_evk, cm7 qualifier). C only: no engine library.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(rt1170_mem_bench LANGUAGES C)

target_sources(app PRIVATE src/main.c)

# -O2 instead of the image's -Os, so that each measured loop has one branch
# per word. The volatile accesses of the loops are unaffected.
set_source_files_properties(src/main.c PROPERTIES COMPILE_OPTIONS -O2)
