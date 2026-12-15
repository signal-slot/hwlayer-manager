# SPDX-License-Identifier: Apache-2.0
#
# i.MX95 Cortex-M7 rpmsg echo. Upstream Zephyr only; see README.md.

cmake_minimum_required(VERSION 3.20.0)

# The board overlay (mailbox, shared memory, resource table, disabled EVK
# peripherals) is the one of tests/board/imx95_m7, so that both apps share
# the same addresses. It is used from there, not copied. Other boards take
# their own boards/<board>.overlay of this app (Zephyr picks it up itself).
if(NOT DEFINED DTC_OVERLAY_FILE AND BOARD MATCHES "^imx95_evk")
  set(DTC_OVERLAY_FILE
      ${CMAKE_CURRENT_LIST_DIR}/../imx95_m7/boards/imx95_evk_mimx9596_m7.overlay)
endif()

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlm_imx95_m7_rpmsg_echo)

target_sources(app PRIVATE src/main.c)

# resource_table.h and addr_translation.h come from Zephyr's
# subsys/ipc/open-amp; libmetal and OpenAMP headers from their modules.
target_include_directories(app PRIVATE
  ${LIBMETAL_INCLUDE_DIR}
  ${OPENAMP_INCLUDE_DIR}
  ${ZEPHYR_BASE}/subsys/ipc/open-amp
)
