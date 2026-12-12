# SPDX-License-Identifier: Apache-2.0
#
# M3-03 board scenes 9 to 12 on the Verdin AM62P's MCU R5F
# (docs/m3-03-board-test-design.md). A separate application next to
# tests/board/am62p_r5f: it builds the same way, with the same board root
# (tests/board) and the same display drivers from yakogl's driver/ module
# (docs/board-test-am62p-r5f.md), and stops where that app stops (README.md,
# "Build").
#
# DRAFT: the image has never been built. Not run on a board; no hardware
# result. The host check is scripts/check-am62p-m3-03-c.sh.

cmake_minimum_required(VERSION 3.20.0)

# Build guard, cheap to remove once yakogl builds its display drivers for the
# 32-bit R5F: stop here, not deep inside yakogl, while its AM62P display
# Kconfig still depends on ARM64. YAKOGL_DIR is read from the cache or the
# environment, else taken from ZEPHYR_EXTRA_MODULES (<yakogl>/driver).
if(NOT DEFINED YAKOGL_DIR AND DEFINED ENV{YAKOGL_DIR})
  set(YAKOGL_DIR $ENV{YAKOGL_DIR})
endif()
if(NOT DEFINED YAKOGL_DIR)
  foreach(m IN LISTS ZEPHYR_EXTRA_MODULES)
    if(EXISTS ${m}/zephyr/Kconfig.am62p)
      set(YAKOGL_DIR ${m}/..)
    endif()
  endforeach()
endif()
if(DEFINED YAKOGL_DIR AND EXISTS ${YAKOGL_DIR}/driver/zephyr/Kconfig.am62p)
  # Same rule as scripts/check-yakogl-r5f-ready.sh (B1): only a lone
  # 'depends on ARM64' (no '||') inside the DSS or DSI config block stops the
  # build, so an upstream 'ARM64 || CPU_CORTEX_R5' passes.
  file(STRINGS ${YAKOGL_DIR}/driver/zephyr/Kconfig.am62p YAKOGL_KCONFIG_LINES)
  set(YAKOGL_ARM64_ONLY FALSE)
  set(YAKOGL_IN_DISPLAY FALSE)
  foreach(l IN LISTS YAKOGL_KCONFIG_LINES)
    if(l MATCHES "^config +([A-Za-z0-9_]+)")
      if(CMAKE_MATCH_1 STREQUAL "YAKOGL_DRV_DSS_AM62P" OR
         CMAKE_MATCH_1 STREQUAL "YAKOGL_DRV_DSI_CDNS_J721E")
        set(YAKOGL_IN_DISPLAY TRUE)
      else()
        set(YAKOGL_IN_DISPLAY FALSE)
      endif()
    elseif(YAKOGL_IN_DISPLAY AND l MATCHES "^[ \t]*depends on ARM64[ \t]*$")
      set(YAKOGL_ARM64_ONLY TRUE)
    endif()
  endforeach()
  if(YAKOGL_ARM64_ONLY)
    message(FATAL_ERROR "needs environment: yakogl display drivers are 64-bit only (see docs/am62p-r5f-yakogl-gap.md)")
  endif()
endif()

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlayer_board_am62p_r5f_m3_03 C)

get_filename_component(HWLAYER_ROOT ${CMAKE_CURRENT_LIST_DIR}/../../.. ABSOLUTE)
# The eight-scene app: its driver binding is used by path, not copied, and
# its scenes.h gives the colours and the rectangle.
set(AM62P_R5F_APP ${HWLAYER_ROOT}/tests/board/am62p_r5f)

# The engine, built as in tests/board/am62p_r5f/CMakeLists.txt: the static
# library of composition-ffi-staticlib, no std, with its own panic handler,
# for the R5F (Armv7-R, hard-float ABI: prj.conf sets CONFIG_FPU and
# CONFIG_FP_HARDABI to match). Cargo decides whether it is up to date.
set(CE_RUST_TARGET armv7r-none-eabihf)
set(CE_CARGO_TARGET_DIR ${CMAKE_BINARY_DIR}/cargo)
set(CE_LIBRARY ${CE_CARGO_TARGET_DIR}/${CE_RUST_TARGET}/release/libcomposition_engine.a)

add_custom_target(composition_engine_build
  COMMAND cargo build --locked --release
          -p composition-ffi-staticlib --no-default-features --features panic-handler
          --target ${CE_RUST_TARGET} --target-dir ${CE_CARGO_TARGET_DIR}
  WORKING_DIRECTORY ${HWLAYER_ROOT}
  BYPRODUCTS ${CE_LIBRARY}
  USES_TERMINAL
  VERBATIM)

add_library(composition_engine STATIC IMPORTED GLOBAL)
set_target_properties(composition_engine PROPERTIES IMPORTED_LOCATION ${CE_LIBRARY})
add_dependencies(composition_engine composition_engine_build)

target_sources(app PRIVATE
  src/main.c
  src/m3_03_scenes.c
  ${AM62P_R5F_APP}/src/hw_am62p.c
  ${HWLAYER_ROOT}/backends/twoplane/ce_twoplane.c)

target_include_directories(app PRIVATE
  src
  ${AM62P_R5F_APP}/src
  ${HWLAYER_ROOT}/backends/twoplane
  ${HWLAYER_ROOT}/crates/composition-ffi/include)

# Overridable at configuration, as in tests/board/am62p_r5f. The scenes'
# own timing, sweep and burst parameters are the M3_* macros at the top of
# src/m3_03_scenes.c (all to be chosen on the board); pass them with
# -DEXTRA_CFLAGS or add them here once chosen.
set(TEST_APP_MAX_WIDTH 1280 CACHE STRING "Application buffer width, pixels")
set(TEST_APP_MAX_HEIGHT 800 CACHE STRING "Application buffer height, pixels")
set(TEST_HOLD_MS 5000 CACHE STRING "Time each photographed state is held, ms")
target_compile_definitions(app PRIVATE
  TEST_APP_MAX_WIDTH=${TEST_APP_MAX_WIDTH}
  TEST_APP_MAX_HEIGHT=${TEST_APP_MAX_HEIGHT}
  TEST_HOLD_MS=${TEST_HOLD_MS})

target_link_libraries(app PRIVATE composition_engine)
