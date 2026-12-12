# SPDX-License-Identifier: Apache-2.0
#
# Readiness wait of the two-plane backend on the Verdin AM62P's MCU R5F,
# with no display (README.md). The backend (backends/twoplane/ce_twoplane.c,
# by path, never copied or edited) and the engine library run the ready,
# failed and timeout cases of the QEMU readiness scenario
# (tests/zephyr/qemu_engine/src/twoplane_ready.c) behind a stub hardware
# layer (src/hw_stub.c) that touches no register. The readiness flag is set
# from a k_timer interrupt or from a second thread, and the R5F's PMU cycle
# counter times the path from the flag to the engine thread's wait.
#
# Built like tests/board/am62p_r5f_m3_03_link: no device-tree overlay, no
# I2C or GPIO, no display driver. Not a display result.

cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlayer_board_am62p_r5f_readiness C)

get_filename_component(HWLAYER_ROOT ${CMAKE_CURRENT_LIST_DIR}/../../.. ABSOLUTE)

# The engine, built exactly as tests/board/am62p_r5f_m3_03_link/CMakeLists.txt
# builds it: composition-ffi-staticlib, no default features, its own panic
# handler, for armv7r-none-eabihf (prj.conf matches the hard-float ABI).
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
  src/hw_stub.c
  src/ccnt.c
  ${HWLAYER_ROOT}/backends/twoplane/ce_twoplane.c)

target_include_directories(app PRIVATE
  src
  ${HWLAYER_ROOT}/backends/twoplane
  ${HWLAYER_ROOT}/crates/composition-ffi/include)

# Repetitions of each timed case, and the core clock the cycle counts are
# converted to ns with. R5F_CORE_HZ is assumed, not read from the board
# (README.md, "Clock"); the app also prints the PMU's rate measured against
# the system timer.
set(TEST_REPS 32 CACHE STRING "Repetitions of each timed case")
set(R5F_CORE_HZ 800000000 CACHE STRING "Assumed MCU R5F core clock, Hz")
target_compile_definitions(app PRIVATE
  TEST_REPS=${TEST_REPS}
  R5F_CORE_HZ=${R5F_CORE_HZ}u)

target_link_libraries(app PRIVATE composition_engine)
