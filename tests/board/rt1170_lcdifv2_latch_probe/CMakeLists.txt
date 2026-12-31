# Does display_write return before the LCDIFv2 of the i.MX RT1170 latches the
# new frame? Cortex-M7 (upstream Zephyr board mimxrt1170_evk, cm7 qualifier).
cmake_minimum_required(VERSION 3.20.0)

# The panel comes from this upstream shield; app.overlay moves its display
# path from the eLCDIF to the LCDIFv2 and fits no other shield (README.md).
if(NOT DEFINED SHIELD)
  set(SHIELD rk055hdmipi4ma0)
endif()

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(rt1170_lcdifv2_latch_probe LANGUAGES C)

target_sources(app PRIVATE src/main.c)
