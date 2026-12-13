# SPDX-License-Identifier: Apache-2.0
#
# The C shims of the AM62P display path. Their register logic is the
# am62p-display crate (rust/), which this module does not build: the image
# links it through libcomposition_engine.a, built from
# composition-ffi-staticlib with the `am62p-display` feature, so that the
# image has one copy of Rust's core and one panic handler (README.md).

if(CONFIG_HWLAYER_AM62P_DISPLAY)
  zephyr_include_directories(include)
  zephyr_library()
  zephyr_library_sources(drivers/yd_zephyr.c)
  zephyr_library_sources_ifdef(CONFIG_HWLAYER_AM62P_DSS drivers/display_am62p_dss.c)
  zephyr_library_sources_ifdef(CONFIG_HWLAYER_AM62P_DSI drivers/dsi_cdns.c)
  zephyr_library_sources_ifdef(CONFIG_HWLAYER_AM62P_SN65DSI8X drivers/bridge_sn65dsi8x.c)
  zephyr_library_sources_ifdef(CONFIG_HWLAYER_AM62P_DISPLAY_TISCI drivers/tisci_zephyr.c)
endif()
