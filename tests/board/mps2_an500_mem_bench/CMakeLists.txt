# The RT1170 mem-bench app (../rt1170_mem_bench/src, not copied) built for
# Zephyr's emulated Cortex-M7 board mps2/an500, to run it under QEMU.
# boards/mps2_an500.overlay provides the memory regions the source names,
# shim/ what the emulated core lacks. C only: no engine library, as there.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(mps2_an500_mem_bench LANGUAGES C)

set(SHIM_DIR ${CMAKE_CURRENT_SOURCE_DIR}/shim)
get_filename_component(BENCH_SRC_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/../rt1170_mem_bench/src ABSOLUTE)

target_sources(app PRIVATE ${BENCH_SRC_DIR}/main.c)
target_include_directories(app PRIVATE ${SHIM_DIR})
# -O2 as ../rt1170_mem_bench does; the shim is read before the source.
set_source_files_properties(${BENCH_SRC_DIR}/main.c PROPERTIES
  COMPILE_OPTIONS "-O2;-include;${SHIM_DIR}/emu_core_shim.h"
  OBJECT_DEPENDS ${SHIM_DIR}/emu_core_shim.h)
