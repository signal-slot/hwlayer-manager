# Frame interval of the default eLCDIF display path on the i.MX RT1170
# Cortex-M7 (upstream Zephyr board mimxrt1170_evk, cm7 qualifier). Needs an
# RK055 panel shield: west build --shield rk055hdmipi4ma0 (README.md).
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(rt1170_vsync_probe LANGUAGES C)

target_sources(app PRIVATE src/main.c)
