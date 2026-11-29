# SPDX-License-Identifier: Apache-2.0
#
# Probe sample of the i.MX95 LDB driver skeleton. Upstream Zephyr only.
# Build with -DZEPHYR_EXTRA_MODULES=<repo>/zephyr-drivers/imx95_ldb; see
# ../../README.md.

cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlm_imx95_ldb_probe)

target_sources(app PRIVATE src/main.c)
