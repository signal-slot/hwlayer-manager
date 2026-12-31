# The RT1170 vsync-probe app (../rt1170_vsync_probe/src, not copied) built for
# Zephyr's emulated Cortex-M7 board mps2/an500, to run it under QEMU.
# boards/mps2_an500.overlay provides the display nodes the source names, sim/
# the devices behind them and the cycle counter, shim/ the clock header.
# No time value it prints means anything.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(mps2_an500_vsync_probe LANGUAGES C)

get_filename_component(PROBE_SRC_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/../rt1170_vsync_probe/src ABSOLUTE)

target_sources(app PRIVATE
  ${PROBE_SRC_DIR}/main.c
  sim/sim_display.c
  sim/sim_timing.c)
target_include_directories(app PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/shim)
