# The RT1170 TCM bench (../rt1170_tcm_bench/src, not copied) built for Zephyr's
# emulated Cortex-M7 board mps2/an500, to run it under QEMU.
# boards/mps2_an500.overlay provides the memory regions the source names;
# shim/fsl_clock.h stands in for hal_nxp's header, and for the cycle counter
# and cache bits that QEMU lacks. No time or cycle count it prints means
# anything.
#
# The library and the ITCM code variant are as in ../rt1170_tcm_bench: by
# default the build runs cargo to make libcomposition_engine.a for
# thumbv7em-none-eabihf (no std, with the halting panic handler, release),
# into this build directory. To link a library built beforehand instead, pass
# -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(mps2_an500_tcm_bench LANGUAGES C)

get_filename_component(REPO_ROOT ${CMAKE_CURRENT_SOURCE_DIR}/../../.. ABSOLUTE)
get_filename_component(BENCH_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/../rt1170_tcm_bench ABSOLUTE)
set(CE_INCLUDE_DIR ${REPO_ROOT}/crates/composition-ffi/include)
set(CE_RUST_TARGET thumbv7em-none-eabihf)

set(COMPOSITION_ENGINE_LIB "" CACHE FILEPATH
  "Prebuilt libcomposition_engine.a; empty to build it with cargo")

if(COMPOSITION_ENGINE_LIB)
  set(CE_LIB ${COMPOSITION_ENGINE_LIB})
  add_custom_target(composition_engine_cargo)
else()
  find_program(CARGO cargo HINTS $ENV{HOME}/.cargo/bin REQUIRED)
  set(CE_CARGO_TARGET_DIR ${CMAKE_BINARY_DIR}/cargo)
  set(CE_LIB ${CE_CARGO_TARGET_DIR}/${CE_RUST_TARGET}/release/libcomposition_engine.a)
  # Always run: cargo itself decides whether anything changed.
  add_custom_target(composition_engine_cargo
    COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${CE_CARGO_TARGET_DIR}
            ${CARGO} build --locked
            -p composition-ffi-staticlib
            --no-default-features --features panic-handler
            --target ${CE_RUST_TARGET} --release
    WORKING_DIRECTORY ${REPO_ROOT}
    BYPRODUCTS ${CE_LIB}
    COMMENT "cargo build composition-ffi-staticlib (${CE_RUST_TARGET}, no std, release)"
    USES_TERMINAL
  )
endif()

add_library(composition_engine STATIC IMPORTED GLOBAL)
set_target_properties(composition_engine PROPERTIES IMPORTED_LOCATION ${CE_LIB})
add_dependencies(composition_engine composition_engine_cargo)

# As in ../rt1170_tcm_bench, with its linker fragment.
if(CONFIG_TCM_BENCH_CODE_ITCM)
  get_filename_component(CE_LIB_NAME ${CE_LIB} NAME)
  if(NOT CE_LIB_NAME STREQUAL "libcomposition_engine.a")
    message(FATAL_ERROR "itcm-code.ld matches libcomposition_engine.a, not ${CE_LIB_NAME}")
  endif()
  zephyr_linker_sources(ITCM_SECTION ${BENCH_DIR}/itcm-code.ld)
endif()

target_sources(app PRIVATE ${BENCH_DIR}/src/main.c)
target_include_directories(app PRIVATE
  ${CE_INCLUDE_DIR} ${CMAKE_CURRENT_SOURCE_DIR}/shim)
target_link_libraries(app PRIVATE composition_engine)
