.. _verdin_am62p_mcu_r5f:

Toradex Verdin AM62P: MCU R5F target
####################################

Overview
********

This directory extends the Toradex Verdin AM62P board of yakogl
(https://github.com/signal-slot/yakogl, ``driver/boards/toradex/verdin_am62p``)
with the MCU-domain Cortex-R5F target that the board tests of hwlayer-manager
run on:

* ``verdin_am62p/am62p54/mcu_r5f0_0`` — MCU-domain Cortex-R5F, loaded by
  Linux remoteproc

The board, its Cortex-A53 target ``verdin_am62p/am62p54/a53`` and the AM62P54
SoC are yakogl's. A build therefore needs yakogl's ``driver/`` Zephyr module,
and ``tests/board`` of hwlayer-manager as board, SoC and devicetree root
(``tests/board/boards/README.md`` there has the command and the build
record).

The display path (DSS1, the DSI host, the SN65DSI83 bridge) is described with
yakogl's bindings and left disabled; an application that drives the panel
enables it in its overlay.

Copied from the showcase at f4e80ed by pull request #6502 and rewritten for
hwlayer-manager.
