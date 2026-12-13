# SPDX-License-Identifier: Apache-2.0
#
# Link probe for the M3-03 app on the Verdin AM62P's MCU R5F
# (tests/board/am62p_r5f_m3_03): the same scenes (m3_03_scenes.c), the same
# two-plane backend and the same engine library, linked for the same board
# target, but with a stub hardware layer (src/hw_stub.c) in place of the DSS
# driver binding (tests/board/am62p_r5f/src/hw_am62p.c) and yakogl's display
# drivers, which build for 64-bit targets only. Its purpose is the link map
# (zephyr/zephyr.map): which archive member supplies __aeabi_memclr4 and the
# other AEABI memory helpers (docs/open-issues.md M3-05).
#
# NOT a board image: it draws nothing and is never flashed. README.md has the
# command and the recorded result.

cmake_minimum_required(VERSION 3.20.0)

# Ring variant (README.md, "Ring variant"), OFF by default: the default image
# is the one that ran on the board on 2026-12-12 and must stay as it is.
option(M3_A53_RINGS "Link .m3_shared and run the A53 ring phase before the scenes" OFF)
if(M3_A53_RINGS)
  list(APPEND EXTRA_DTC_OVERLAY_FILE ${CMAKE_CURRENT_LIST_DIR}/rings.overlay)
  list(APPEND EXTRA_CONF_FILE ${CMAKE_CURRENT_LIST_DIR}/rings.conf)
endif()

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(hwlayer_board_am62p_r5f_m3_03_link C)

get_filename_component(HWLAYER_ROOT ${CMAKE_CURRENT_LIST_DIR}/../../.. ABSOLUTE)
# The M3-03 app and the eight-scene app, used by path only: the scenes and
# their headers (m3_03.h includes scenes.h for the colours and the
# rectangle). Nothing is copied or edited there.
set(M3_03_APP ${HWLAYER_ROOT}/tests/board/am62p_r5f_m3_03)
set(AM62P_R5F_APP ${HWLAYER_ROOT}/tests/board/am62p_r5f)

# The engine, built exactly as tests/board/am62p_r5f_m3_03/CMakeLists.txt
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
  ${M3_03_APP}/src/m3_03_scenes.c
  ${HWLAYER_ROOT}/backends/twoplane/ce_twoplane.c)

target_include_directories(app PRIVATE
  ${M3_03_APP}/src
  ${AM62P_R5F_APP}/src
  ${HWLAYER_ROOT}/backends/twoplane
  ${HWLAYER_ROOT}/crates/composition-ffi/include)

# The same defaults as the M3-03 app, so that the application buffers (and
# RAM use) are those of the real image.
set(TEST_APP_MAX_WIDTH 1280 CACHE STRING "Application buffer width, pixels")
set(TEST_APP_MAX_HEIGHT 800 CACHE STRING "Application buffer height, pixels")
set(TEST_HOLD_MS 5000 CACHE STRING "Time each photographed state is held, ms")
target_compile_definitions(app PRIVATE
  TEST_APP_MAX_WIDTH=${TEST_APP_MAX_WIDTH}
  TEST_APP_MAX_HEIGHT=${TEST_APP_MAX_HEIGHT}
  TEST_HOLD_MS=${TEST_HOLD_MS})

target_link_libraries(app PRIVATE composition_engine)

if(M3_A53_RINGS)
  set(M3_RINGS_SAMPLES 16 CACHE STRING "Latency samples per group (the producer's --samples)")
  set(M3_RINGS_HELLO_MS 45000 CACHE STRING "How long the R5F waits for the producer's HELLO, ms")
  target_sources(app PRIVATE src/rings_main.c src/ring_probe.c)
  target_include_directories(app PRIVATE ${HWLAYER_ROOT}/tests/board/am62p_r5f_m3_03_a53)
  target_compile_definitions(app PRIVATE
    M3_A53_RINGS=1
    M3_RP_SAMPLES=${M3_RINGS_SAMPLES}u
    M3_RINGS_HELLO_MS=${M3_RINGS_HELLO_MS}u)
  zephyr_linker_sources(SECTIONS rings.ld)
endif()
