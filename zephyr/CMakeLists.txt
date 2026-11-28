# SPDX-License-Identifier: Apache-2.0
#
# Zephyr module of the composition engine (docs/m3-05-zephyr-module-design.md).
# Builds libcomposition_engine.a with cargo and links it into the image.

if(CONFIG_COMPOSITION_ENGINE)

# The module root; Zephyr sets the variable from the module name.
if(ZEPHYR_HWLAYER_MANAGER_MODULE_DIR)
  set(CE_ROOT ${ZEPHYR_HWLAYER_MANAGER_MODULE_DIR})
else()
  get_filename_component(CE_ROOT ${CMAKE_CURRENT_LIST_DIR}/.. ABSOLUTE)
endif()

if(CONFIG_CPU_CORTEX_R5)
  set(CE_RUST_TARGET armv7r-none-eabihf)
elseif(CONFIG_CPU_CORTEX_M7)
  set(CE_RUST_TARGET thumbv7em-none-eabihf)
else()
  message(FATAL_ERROR "COMPOSITION_ENGINE: no Rust target for this CPU")
endif()

# Cargo writes into the build tree, never into the module.
set(CE_CARGO_TARGET_DIR ${CMAKE_BINARY_DIR}/cargo)
set(CE_LIBRARY ${CE_CARGO_TARGET_DIR}/${CE_RUST_TARGET}/release/libcomposition_engine.a)

add_custom_target(composition_engine_build
  COMMAND cargo build --locked --release
          -p composition-ffi-staticlib --no-default-features --features panic-handler
          --target ${CE_RUST_TARGET} --target-dir ${CE_CARGO_TARGET_DIR}
  WORKING_DIRECTORY ${CE_ROOT}
  BYPRODUCTS ${CE_LIBRARY}
  USES_TERMINAL
  VERBATIM)

add_library(composition_engine STATIC IMPORTED GLOBAL)
set_target_properties(composition_engine PROPERTIES IMPORTED_LOCATION ${CE_LIBRARY})
add_dependencies(composition_engine composition_engine_build)

zephyr_include_directories(${CE_ROOT}/crates/composition-ffi/include)
zephyr_link_libraries(composition_engine)

if(CONFIG_COMPOSITION_ENGINE_TWOPLANE)
  zephyr_library()
  zephyr_library_sources(${CE_ROOT}/backends/twoplane/ce_twoplane.c)
  zephyr_include_directories(${CE_ROOT}/backends/twoplane)
endif()

endif()
