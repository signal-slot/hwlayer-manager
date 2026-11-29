# SPDX-License-Identifier: Apache-2.0
#
# The AM62P board test's scene sequence in an upstream Zephyr image for
# qemu_cortex_r5 (README.md). The engine library, the scene sequence and the
# two-plane backend are the ones of tests/board/am62p_r5f, taken by relative
# path. The board, the SoC and the toolchain are upstream Zephyr's; the
# display driver is a fake in src/hw_qemu.c. Nothing private is used.

cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlayer_qemu_am62p_r5f_scenes C)

get_filename_component(HWLAYER_ROOT ${CMAKE_CURRENT_LIST_DIR}/../../.. ABSOLUTE)
set(BOARD_TEST_DIR ${HWLAYER_ROOT}/tests/board/am62p_r5f)

# The engine: built as in tests/board/am62p_r5f/CMakeLists.txt. The static
# library of composition-ffi-staticlib, no std, with its own panic handler,
# for Armv7-R with the hard-float ABI (prj.conf sets CONFIG_FPU and
# CONFIG_FP_HARDABI to match). Cargo decides whether it is up to date, so it
# runs at every build.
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
  src/hw_qemu.c
  ${BOARD_TEST_DIR}/src/scenes.c
  ${HWLAYER_ROOT}/backends/twoplane/ce_twoplane.c)

target_include_directories(app PRIVATE
  src
  ${BOARD_TEST_DIR}/src
  ${HWLAYER_ROOT}/backends/twoplane
  ${HWLAYER_ROOT}/crates/composition-ffi/include)

target_link_libraries(app PRIVATE composition_engine)
