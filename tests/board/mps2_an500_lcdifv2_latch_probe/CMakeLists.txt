# The RT1170 LCDIFv2 latch-probe app (../rt1170_lcdifv2_latch_probe/src, not
# copied) and Zephyr's own LCDIFv2 display driver, built for the emulated
# Cortex-M7 board mps2/an500 to run them under QEMU.
# boards/mps2_an500.overlay provides the display nodes and the RAM, sim/ the
# controller behind them, shim/ the NXP headers and the cycle counter.
# No time value it prints describes an RT1170.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(mps2_an500_lcdifv2_latch_probe LANGUAGES C)

set(SHIM_DIR ${CMAKE_CURRENT_SOURCE_DIR}/shim)
get_filename_component(PROBE_SRC_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/../rt1170_lcdifv2_latch_probe/src ABSOLUTE)

target_sources(app PRIVATE ${PROBE_SRC_DIR}/main.c sim/sim_lcdifv2.c)
# For the app and for Zephyr's display_mcux_lcdifv2.c.
zephyr_include_directories(${SHIM_DIR})
# This shim is read before the app's source, and only by it.
set_source_files_properties(${PROBE_SRC_DIR}/main.c PROPERTIES
  COMPILE_OPTIONS "-include;${SHIM_DIR}/emu_app_shim.h"
  OBJECT_DEPENDS ${SHIM_DIR}/emu_app_shim.h)
