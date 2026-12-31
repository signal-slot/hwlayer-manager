# The RT1170 producer-bench app (../rt1170_producer_bench/src, not copied)
# built for Zephyr's emulated Cortex-M7 board mps2/an500, to run it under QEMU.
# C only: no engine library. boards/mps2_an500.overlay provides the memories
# the source needs; shim/fsl_clock.h stands in for hal_nxp's header and for the
# core registers QEMU does not model.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(mps2_an500_producer_bench LANGUAGES C)

get_filename_component(BENCH_SRC_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/../rt1170_producer_bench/src ABSOLUTE)

target_sources(app PRIVATE ${BENCH_SRC_DIR}/main.c)
target_include_directories(app PRIVATE shim)

# -O2, as ../rt1170_producer_bench/CMakeLists.txt sets it.
set_source_files_properties(${BENCH_SRC_DIR}/main.c PROPERTIES COMPILE_OPTIONS -O2)
