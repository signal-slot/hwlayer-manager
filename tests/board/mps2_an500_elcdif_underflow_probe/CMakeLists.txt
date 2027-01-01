# The RT1170 eLCDIF underflow app (../rt1170_elcdif_underflow_probe/src, not
# copied) built for Zephyr's emulated Cortex-M7 board mps2/an500, to run it under
# QEMU. boards/mps2_an500.overlay provides the display nodes and the RAM, sim/
# the eLCDIF behind them, shim/ the NXP headers and the cycle counter.
# No time value it prints describes an RT1170.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(mps2_an500_elcdif_underflow_probe LANGUAGES C)

set(SHIM_DIR ${CMAKE_CURRENT_SOURCE_DIR}/shim)
get_filename_component(PROBE_SRC_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/../rt1170_elcdif_underflow_probe/src ABSOLUTE)

target_sources(app PRIVATE ${PROBE_SRC_DIR}/main.c sim/sim_elcdif.c)
target_include_directories(app PRIVATE ${SHIM_DIR})
# The counter shim is read before the source, and only by it.
set_source_files_properties(${PROBE_SRC_DIR}/main.c PROPERTIES
  COMPILE_OPTIONS "-include;${SHIM_DIR}/emu_dwt_shim.h"
  OBJECT_DEPENDS ${SHIM_DIR}/emu_dwt_shim.h)
