# SPDX-License-Identifier: Apache-2.0
#
# i.MX95 Cortex-M7: read-only DPU identification / status register probe.
# Built with upstream Zephyr only; see README.md for the pinned versions.

cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlm_imx95_m7_dpu_probe)

target_sources(app PRIVATE src/main.c)
