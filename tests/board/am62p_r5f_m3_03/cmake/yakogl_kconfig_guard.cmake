# SPDX-License-Identifier: Apache-2.0
#
# Build guard rule shared with scripts/check-yakogl-r5f-ready.sh (B1):
# yakogl_kconfig_arm64_only(<kconfig file> <out var>) sets <out var> to TRUE
# when the DSS or DSI display config (YAKOGL_DRV_DSS_AM62P,
# YAKOGL_DRV_DSI_CDNS_J721E) cannot be built for the 32-bit R5F, else FALSE.
# A dependency expression excludes the R5F when it names ARM64 and has no
# '||' (so 'ARM64 || CPU_CORTEX_R5' passes). It counts as a 'depends on' of
# the config, written on one line or over several with a backslash, or as an
# enclosing 'if <expr> ... endif' block. Helper symbols are not followed.
# Keep in step with the awk in the check script; the test is
# scripts/check-yakogl-r5f-ready-guard.test.sh.

function(_yakogl_expr_arm64_only expr out)
  set(${out} FALSE PARENT_SCOPE)
  if(expr MATCHES "\\|\\|")
    return()
  endif()
  if(expr MATCHES "(^|[^A-Za-z0-9_])ARM64($|[^A-Za-z0-9_])")
    set(${out} TRUE PARENT_SCOPE)
  endif()
endfunction()

function(yakogl_kconfig_arm64_only file out)
  # Read the raw text: file(STRINGS) would join backslash lines itself with
  # a ';'. Join continuations by hand into one logical line each, then escape
  # ';' and '[' ']' so a list keeps every line whole.
  file(READ ${file} text)
  string(REGEX REPLACE "\\\\[ \t]*\r?\n" " " text "${text}")
  string(REPLACE ";" "," text "${text}")
  string(REPLACE "[" "(" text "${text}")
  string(REPLACE "]" ")" text "${text}")
  string(REPLACE "\n" ";" logical "${text}")

  set(result FALSE)
  set(in_display FALSE)
  set(arm_if_depth 0)    # enclosing 'if' blocks that exclude the R5F
  set(if_stack "")       # one TRUE/FALSE per open 'if'
  foreach(l IN LISTS logical)
    string(REGEX REPLACE "[ \t]*#.*$" "" l "${l}")
    if(l MATCHES "^[ \t]*if[ \t]+(.*[^ \t])[ \t]*$")
      _yakogl_expr_arm64_only("${CMAKE_MATCH_1}" a)
      list(APPEND if_stack ${a})
      if(a)
        math(EXPR arm_if_depth "${arm_if_depth} + 1")
      endif()
    elseif(l MATCHES "^[ \t]*endif[ \t]*$")
      list(LENGTH if_stack n)
      if(n GREATER 0)
        math(EXPR last "${n} - 1")
        list(GET if_stack ${last} a)
        list(REMOVE_AT if_stack ${last})
        if(a)
          math(EXPR arm_if_depth "${arm_if_depth} - 1")
        endif()
      endif()
    elseif(l MATCHES "^(menu)?config[ \t]+([A-Za-z0-9_]+)")
      if(CMAKE_MATCH_2 STREQUAL "YAKOGL_DRV_DSS_AM62P" OR
         CMAKE_MATCH_2 STREQUAL "YAKOGL_DRV_DSI_CDNS_J721E")
        set(in_display TRUE)
        if(arm_if_depth GREATER 0)
          set(result TRUE)
        endif()
      else()
        set(in_display FALSE)
      endif()
    elseif(in_display AND l MATCHES "^[ \t]*depends on[ \t]+(.*[^ \t])[ \t]*$")
      _yakogl_expr_arm64_only("${CMAKE_MATCH_1}" a)
      if(a)
        set(result TRUE)
      endif()
    endif()
  endforeach()
  set(${out} ${result} PARENT_SCOPE)
endfunction()
