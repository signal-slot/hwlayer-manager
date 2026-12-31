/* ce_blend and what it runs per call: the entry point (composition_ffi) and the
 * blender (composition_blend: pixel loop, run scan, coverage map), as the link
 * keeps them; no KEEP, so unused functions are still dropped. Included in
 * Zephyr's ITCM output section, which comes before .text.
 *
 * Not the whole archive: it also holds memcpy, memset and division helpers. If
 * the link takes those, start-up code calls them before Zephyr has copied the
 * ITCM section from flash, and the image does not boot. */
*libcomposition_engine.a:composition_ffi-*(.text .text.*)
*libcomposition_engine.a:composition_blend-*(.text .text.*)
