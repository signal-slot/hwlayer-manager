# Requested priority versus enforced ownership (SoW §7, safety paragraph)

SoW §7 ends: "For safety-related use cases, separate the engine's requested priority from enforced
ownership/protection on the actual SoC. Demonstration of an R5F safety plane surviving an A53
application crash is evidence of a particular configuration, not a general safety guarantee."

This is a desk note. It was written from the engine source and from the repository's existing
docs only. No board, device or run was involved, and it records no measurement.

Tags used on every statement:

- **read from source**: stated by a source file or by a repository doc that quotes its source.
  Where a doc itself reports a result from a run, this note repeats only what the doc says about
  its source, and does not take the result over.
- **inferred**: follows from read material, but no source states it.
- **not measured**: nothing in the repository measures it; it is a gap.

## Part 1. The engine side

Files read: `crates/composition-core/src/types.rs`, `planner.rs`, `caps.rs`, `backend.rs`.

1. The API has no field, flag or type named priority, protected, safety or owner. A search of
   `crates/composition-core/src` for those words finds only one unrelated comment in
   `presentation.rs` ("still protected", about a pending buffer). **read from source**
2. A `Layer` carries `buffer`, `source`, `destination`, `z_order`, `alpha`, `blend` and
   `transform`. **read from source** (`types.rs`)
3. The only ordering input is `Layer::z_order`: larger is closer to the viewer, and equal values
   stack in frame order, later on top. **read from source** (`types.rs`)
4. `z_order` states where a layer sits in the stack. It does not state that a layer must survive.
   **inferred** from items 2 and 3: nothing in `Layer` can say "keep this one".
5. The planner maps every layer of the frame onto a hardware plane or rejects the whole frame,
   unless the client allows pre-composition with a non-empty compose mask. Then, only for a frame
   that does not fit the planes as it is, a contiguous run of masked layers may be blended into
   the buffer of the layer beneath it, which must have been registered
   `BufferFlags::ENGINE_WRITABLE`; other conditions apply too. With a mask of 0 nothing is
   composed. **read from source** (`planner.rs` module comment and `plan_with_mask`)
   (Corrected 2026-12-31: items 5, 8 and 15 and the Summary said there was no composition, and
   item 5 quoted the module comment as "There is no fallback composition". That was true when
   written, 2026-11-29; pre-composition changed the comment on 2026-12-24.)
6. When no assignment exists the planner returns `PlanError::NoPlane { layer, reasons }`. When
   assignments exist but the backend refuses all of them it returns `BackendRejected`.
   **read from source** (`planner.rs`)
7. A layer that lies entirely off the output gets no plane. The planner drops it silently, and
   this is a geometry rule, not a priority rule. **read from source** (`planner.rs` module
   comment; `advise.rs` mentions the same case)
8. So a visible layer has three outcomes: it is placed on a plane, it is planned to be blended
   (only if the client put it in the compose mask), or the frame is rejected. The planner does
   not drop or rescale a lower-priority layer to make a frame fit, and it blends nothing the
   client did not allow; it draws nothing itself. **inferred** from items 5 to 7
9. Which layer the planner fails on is decided by search order. The search runs bottom to top and
   reports the layer it could not get past. A top-of-stack layer is therefore not favoured over a
   bottom one when planes run out. **inferred** from the planner header and `NoPlane.layer`
10. The search is deterministic and does not rank assignments by cost. **read from source**
    (`planner.rs` module comment)
11. `Capabilities::planes` "lists only the planes the lease actually grants" on a leased DRM
    device. The engine takes the plane list as given. **read from source** (`caps.rs`)
12. Which planes a backend lists is the only place where an ownership fact reaches the engine,
    and the engine does not check it. It cannot tell a plane that the SoC denies to this core
    from one it has not been offered. **inferred**
13. The backend trait has `capabilities`, `check`, `commit`, `poll_event` and readiness hooks. It
    has no call that reports who owns a plane or register region, and none that asks for
    protection. **read from source** (`backend.rs`)
14. The engine does not configure memory protection, firewalls, cache attributes or DMA access.
    The crate has no dependencies and forbids unsafe code. **inferred** from items 11 and 13
15. Conclusion for the engine: any "priority" an application wants is expressed as z-order, and
    the engine's guarantee is "every visible layer is shown, on a plane or, where the client's
    compose mask allows it, by blending, or the frame is rejected". It does not
    enforce ownership of any plane, register or buffer. **inferred**
16. Whether a backend keeps a plane in place when the application crashes is not an engine
    property. The engine runs in the application's process or core. **inferred**

Gap for the engine (**not measured**): the repository has no case that marks one layer as
mandatory. It cannot show that a frame with a mandatory layer is either kept whole or rejected,
because the API cannot express a mandatory layer. A client can keep a layer out of the compose
mask, so that it is never blended into the layer beneath, but that does not mark it as mandatory:
if the frame cannot be planned, the whole frame is still rejected. Plan #476 runs a host test for
priority layers under another item; this note does not decide its outcome.

## Part 2. The SoC side

### AM62P (docs: `am62p-dss-sharing-source.md`, `am62p-dss-source.md`, `twoplane-backend.md`, `m3-am62p-risks.md`, `wp4-difference-matrix.md`, `am62p-imx95-matrix.md`)

1. TI's documented sharing is by partition, not by arbitration: separate register regions
   (`common`, `common1`), one write owner per video port, a pipeline that belongs to one core, and
   a firewall that makes the other core read-only. **read from source**
   (`am62p-dss-sharing-source.md`, section (d))
2. Layout 1 of TI's example: the remote core owns VP1 and OVR1 and the `common` region, and Linux
   keeps one plane (VID) on that port with `common1`. **read from source** (same doc, section (b))
3. In shared mode the Linux tidss driver reads the DT properties `ti,dss-shared-mode*` and prunes
   what it manages to what Linux owns. It skips global init, PM-domain attach and runtime PM.
   **read from source** (`am62p-dss-source.md`; sharing doc)
4. The doc says the framebuffer lives in a reserved `no-map` region, firewalled so only the DSS
   and the remote core reach it. **read from source** (sharing doc, section (b) table)
5. The doc says a firewall function gives the RTOS core read, write, cache and debug access to
   the DSS regions and the Linux core read-only access. **read from source** (sharing doc)
6. The enforcement mechanism for the split is therefore a firewall configured outside the engine,
   plus the shared-mode kernel properties that make Linux stay within its part. The configuration
   is made in TI's boot and device-manager code in TI's example. **inferred** from items 1 to 5
   and the doc's remark that the example puts it in SBL or DM code
7. The documented remote core in TI's example is the Device Manager R5, not the MCU R5F that the
   repository's board test targets. **read from source** (sharing doc, section (b))
8. Whether the MCU R5F has a TISCI host assignment and a firewall entry for the DSS and for the
   framebuffer memory is unknown. The TISCI host IDs and `ti,sci-dev-id` values were not found.
   **not measured**
9. Whether the Toradex kernel for the Verdin AM62P carries `ti,dss-shared-mode` is unknown.
   Mainline `tidss_drv.c` has no shared mode. **read from source** (mainline absence);
   Toradex side **not measured**
10. The repository's AM62P column says what enforces the split is "not recorded in any document",
    and the TI resource-management and firewall setup is not described in this repository.
    **read from source** (`am62p-imx95-matrix.md`, `wp4-difference-matrix.md`)
11. If both cores write the same region, the sharing doc expects clobbered configuration, a shared
    GO latch, power and clock gating by Linux, interrupt ack races and teardown under a running
    core. **inferred** by that doc; no source it read says what the hardware does
12. The two-plane backend's firmware design puts an application plane (RGB565, zpos 0) beneath a
    safety plane (ARGB8888 premultiplied, zpos 1) and has "an obligatory safety layer".
    **read from source** (`imx95-m7-backend-contract.md`, quoting the backend)
13. That obligation is a property of the backend's plane set. It is not an enforcement of the
    safety plane's memory or registers against the other core. **inferred** from item 12 and
    Part 1
14. Memory ordering and caches between the R5F, the display controller and the producer, and the
    timing of latches, are listed as things the host test cannot show. **read from source**
    (`twoplane-backend.md`)
15. The risk register lists "Linux tidss still owns the DSS" (R3) and the missing safety-flip and
    producer-failure results under real R5F/DSS concurrency (M3-03, M3-05) as open.
    **read from source** (`m3-am62p-risks.md`)

### i.MX95 (docs: `imx95-m7-*.md`, `imx95-sm-display-lm.md`, `imx95-m7-scmi.md`, `wp4-difference-matrix.md`, `am62p-imx95-matrix.md`)

1. The ownership decision is made by the System Manager (SM) configuration, which assigns
   resources to logical machines (LMs). In the stock EVK configuration read, the display blocks
   (`DC`, `DC0`, `DC1`, `LVDS`, `BLK_CTRL_DISPLAYMIX`, the display clocks and PLL) belong to the
   A55 non-secure agent with `OWNER`. The M7 logical machine lists no display, pixel-clock, LVDS
   or DSI entry. **read from source** (`imx95-sm-display-lm.md`, imx-sm configuration)
2. In that cfg syntax `OWNER` means full TRDC permission plus full SCMI API permission. The
   display controller blocks carry TRDC entries (`MBC_D0`, `MDAC_*`, `DFMT1`). **read from source**
   (same doc)
3. The doc's design to give the M7 the display moves those resources from the A55 non-secure
   agent to the M7 logical machine, so Linux loses them. **read from source** (the doc's design
   section); that it would work is **not measured**
4. SCMI grants clock and power control but not register access. Register access needs the
   resource-protection (domain) configuration. A clock or power request from a machine that does
   not own the resource is denied by the SM. **read from source** for the SCMI part; the
   domain-assignment requirement is **inferred** (`imx95-m7-scmi.md` says this follows from the
   calls and is untested)
5. Because shared PLLs and clocks are set by an exclusive owner, a split where Linux keeps one
   plane and the M7 the other is not expressible by SCMI alone. **inferred**
   (`imx95-m7-scmi.md`)
6. The M7's MPU does not enforce system-level ownership. Zephyr programs its cacheable region
   from the chosen SRAM node, rounded up to a power of two (a 42 MiB window becomes a 64 MiB
   region), which is larger than the window Zephyr believes it owns. **read from source**
   (`imx95-m7-fb-memory.md`, sections 4 and 7)
7. Whether the system fabric lets the M7 touch Linux memory at all is a System Manager and
   resource-domain question that the doc did not examine. **not measured**
8. The DPU node has no `iommus`, `memory-region` or `dma-ranges` in the Linux device tree, so the
   DPU sees system addresses unchanged. **read from source** (absence) and inferred (reading)
   (`imx95-m7-memory-map.md`)
9. No file read states which masters or address windows the DISPLAYMIX NoC can reach. **read from
   source** ("nothing found")
10. The doc's reading that the DPU's bus transactions are limited by its owner's DDR grants is
    **inferred** from the `DFMT1` entries. No source states it.
11. A framebuffer for the M7 path must sit in a carve-out that Linux neither maps nor allocates,
    with a matching `reserved-memory` entry and TRDC permission for the display master domains.
    This is **not designed in detail** and is **not measured**. **read from source**
    (`imx95-sm-display-lm.md`, `imx95-m7-fb-memory.md`)
12. The stock EVK configuration lists overlapping DDR ranges for the M7 and the A55 non-secure
    agent. Whether the SM tolerates the overlap or the TRDC resolves it was not checked.
    **read from source** (the overlap); its effect **not measured**
13. The Zephyr SCMI clock helper returns 0 without acting when a clock has restrictions and state
    control is not allowed. A denied enable can therefore look like success. **read from source**
    (`imx95-m7-scmi.md`)
14. The repository states that who may own the DPU is not established, and that on the M7 path
    the backend contract has no lease, so the display can be lost if its owner takes it back or
    the DPU is reset. **read from source** (`am62p-imx95-matrix.md`, `imx95-m7-backend-contract.md`)
15. Cache and DMA visibility on the M7: a clean of the buffer's lines before the DPU is pointed at
    it, or a non-cacheable region, is how the doc proposes to make CPU writes visible to the DPU.
    These are rules stated for the design. **read from source**; whether they hold on the board
    is **not measured**

### What the two SoCs have in common, and what they leave open

- On both, enforcement is a SoC configuration (firewall and TISCI on AM62P; TRDC and System
  Manager on i.MX95) outside the engine. **inferred**
- The existence of a configuration that denies the other core is not shown for either SoC in this
  repository. For the AM62P it is documented for TI's own example. For the i.MX95 the repository
  has a design, not a result. **read from source** for the documents, **not measured** for the
  effect
- For neither SoC is there a statement of what happens to the protected plane when the
  non-owning core crashes mid-commit. The AM62P sharing doc itself marks the crash-isolation
  point as the demo page's statement only. **read from source**; the behaviour is **not measured**

## Part 3. What an R5F-plane-survives-A53-crash demonstration would and would not show

Nothing here is a result. The statements say what such a demonstration could support.

### What it would show

1. That, in one specific firmware, device-tree, firewall and boot configuration, the panel kept
   being driven by the R5F after the A53 application or kernel stopped. This is what TI's Display
   Cluster demo is documented as claiming. **read from source** (`am62p-dss-sharing-source.md`);
   a repository run of it is **not measured**
2. That in that configuration the R5F's registers and plane survived whatever the A53 did before
   it stopped. **inferred**
3. That the R5F's write path does not depend on a live A53 for display refresh. **inferred**

### What it would not show

1. It would not show that the engine guarantees a safety layer. The engine has no mandatory-layer
   concept (Part 1). **inferred**
2. It would not show that the guarantee holds with a different configuration. Without shared
   mode, "a Linux crash during an R5F run proves nothing". **read from source**
   (`am62p-dss-sharing-source.md`, section (d))
3. It would not show that the other core cannot corrupt the safety plane. A crash is one failure
   mode. A wild write, a stuck DMA, a bad GO write or a rogue producer is a different one, and
   only a firewall or domain denial stops it. **inferred**
4. It would not show that the firewall or domain assignment is the reason the plane survived,
   unless the run also shows the other core's access being denied. Surviving a crash is also
   explained by the A53 simply not touching the plane. **inferred**
5. It would not carry over to the MCU R5F unless the MCU R5F has its own access and firewall
   entry. The documented example is the Device Manager R5. **read from source** (sharing doc);
   the MCU case **not measured**
6. It would not carry over to the i.MX95. There the owner and the denial are set by the SM
   configuration, and the M7 path has no recorded result. **read from source**
   (`am62p-imx95-matrix.md`); **not measured**
7. It would not show timing guarantees: the doc lists latch timing and real concurrency as outside
   host tests, and no measurement covers them. **read from source** (`twoplane-backend.md`);
   **not measured**
8. It would not show cache, DMA and memory-ordering safety between producer and display
   controller. **read from source** (`twoplane-backend.md`); **not measured**
9. It would not exercise a Linux crash that happens in the middle of a commit that shares a GO bit
   with the R5F, unless the test arranges that case. The sharing doc expects a shared latch in
   the unpartitioned case. **inferred**
10. It would not show recovery: whether tidss can be rebound afterwards without a reboot is an open
    question in the sharing doc. **read from source**; **not measured**
11. It is one configuration at one software version. A change to the kernel, firmware, firewall
    table or device tree voids the claim, which is what SoW §7 means by "not a general safety
    guarantee". **inferred**

### What a report of such a demonstration should state

Each of these is **inferred** as good practice for the SoW §7 separation.

- The requested priority (z-order and which layer is meant to be mandatory) and the enforced
  mechanism (firewall entries, domain assignment, reserved memory) listed separately.
- The exact configuration: firmware image, device-tree overlay, firewall or SM configuration,
  kernel version.
- The failure that was injected, and the ones that were not.
- Whether the non-owning core's access was shown to be denied, or only shown to be absent.

## Summary

- The engine's ordering request is `z_order`. Its guarantee is "show every visible layer or
  reject the frame": on planes only with a compose mask of 0, and with blending of masked layers
  if the client allows it. **read from source**, with the consequence **inferred**
- The engine enforces no ownership. **inferred**
- Enforcement on AM62P is a firewall and partitioned shared mode. On i.MX95 it would be the SM
  and TRDC configuration. For the repository's targets (MCU R5F, M7) neither is established.
  **read from source** for the documents, **not measured** for the effect
- A crash-survival demonstration supports a claim about one configuration only. **inferred**
