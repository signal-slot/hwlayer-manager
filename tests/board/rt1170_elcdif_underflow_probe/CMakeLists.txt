# Does the eLCDIF driver's display_write return early after a TX FIFO underflow?
# Cortex-M7 of the i.MX RT1170 (upstream Zephyr board mimxrt1170_evk, cm7).
cmake_minimum_required(VERSION 3.20.0)

# The display timings come from an RK055 panel shield. Default: the panel with
# upstream support for this board; "west build --shield" overrides it (README.md).
if(NOT DEFINED SHIELD)
  set(SHIELD rk055hdmipi4ma0)
endif()

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(rt1170_elcdif_underflow_probe LANGUAGES C)

target_sources(app PRIVATE src/main.c)
