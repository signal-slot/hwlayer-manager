# The RT1170 frame-bench app (../rt1170_frame_bench/src, not copied) built for
# Zephyr's emulated Cortex-M7 board mps2/an500, to run it under QEMU. Every
# time it prints there is meaningless (README.md).
#
# The library is linked exactly as ../rt1170_frame_bench does: by default the
# build runs cargo to make libcomposition_engine.a for thumbv7em-none-eabihf
# (no std, with the halting panic handler, release), into this build
# directory. To link a library built beforehand instead, pass
# -DCOMPOSITION_ENGINE_LIB=/path/to/libcomposition_engine.a.
cmake_minimum_required(VERSION 3.20.0)

find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(mps2_an500_frame_bench LANGUAGES C)

get_filename_component(REPO_ROOT ${CMAKE_CURRENT_SOURCE_DIR}/../../.. ABSOLUTE)
get_filename_component(BENCH_SRC_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/../rt1170_frame_bench/src ABSOLUTE)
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

target_sources(app PRIVATE ${BENCH_SRC_DIR}/main.c)
# include/ holds the stand-in fsl_clock.h, which also replaces the registers
# that QEMU does not model.
target_include_directories(app PRIVATE ${CE_INCLUDE_DIR} include)
target_link_libraries(app PRIVATE composition_engine)

# As ../rt1170_frame_bench does for the drawing loop.
set_source_files_properties(${BENCH_SRC_DIR}/main.c PROPERTIES COMPILE_OPTIONS -O2)
