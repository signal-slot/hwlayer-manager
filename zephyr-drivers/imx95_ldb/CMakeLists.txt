# SPDX-License-Identifier: Apache-2.0
#
# i.MX95 LDB/LVDS driver skeleton (out-of-tree Zephyr module).

if(CONFIG_IMX95_LDB)
  zephyr_include_directories(include)
  zephyr_library()
  zephyr_library_sources(drivers/imx95_ldb.c)
endif()
