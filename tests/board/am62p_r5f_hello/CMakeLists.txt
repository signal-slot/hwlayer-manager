# SPDX-License-Identifier: Apache-2.0
#
# Hello for the Verdin AM62P's MCU R5F: the console, the system timer and the
# remoteproc resource table of the board verdin_am62p/am62p54/mcu_r5f0_0, no
# display. The board's R5F files are this repository's (tests/board, given as
# BOARD_ROOT, SOC_ROOT and DTS_ROOT); the board they extend and the AM62P54
# SoC are yakogl's (its driver/ Zephyr module). README.md has the command.

cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlayer_board_am62p_r5f_hello C)

target_sources(app PRIVATE src/main.c)
