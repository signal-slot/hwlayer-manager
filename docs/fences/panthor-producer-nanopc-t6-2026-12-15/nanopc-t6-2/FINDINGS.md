# panthor producer-fence survey, second NanoPC-T6 (read-only)

Portability evidence only; no M1-M3 claim. Raw outputs sit beside this file (redacted).
Method: ssh, read-only commands; no installs, no module loads, no display commit, no reboot, card0 not opened.

- observed (nanopc-t6-2, 2026-12-15): kernel `6.18.65-current-rockchip64`, date 2026-12-15 06:34 UTC (uname.txt); boot id recorded in uname.txt.
- observed (nanopc-t6-2, 2026-12-15): config (config.txt): CONFIG_DRM_PANTHOR=m, CONFIG_DRM_PANFROST=m, CONFIG_SYNC_FILE=y, `# CONFIG_SW_SYNC is not set`, `# CONFIG_DRM_VGEM is not set`.
- observed (nanopc-t6-2, 2026-12-15): panthor is card1 + renderD128 (by-path `platform-fb000000.gpu-card/-render`, DRIVER=panthor, compatible rockchip,rk3588-mali); card0 is rockchip-drm (dri.txt, dri-sysfs.txt).
- observed (nanopc-t6-2, 2026-12-15): dmesg: `Mali-G610 id 0xa867`, CSF firmware interface v1.5.0, `Initialized panthor 1.5.0 for fb000000.gpu on minor 1`; "Firmware protected mode entry not be supported, ignoring" (dmesg.txt, yakogl-run marker lines filtered out).
- observed (nanopc-t6-2, 2026-12-15): no Mesa on the board: none of libegl1, libgbm1, libgl1-mesa-dri, mesa-vulkan-drivers, libvulkan1 installed; no libEGL/libgbm/libvulkan/panfrost_dri/libGLES files anywhere on the root filesystem; no libdrm package (packages.txt).
- observed (nanopc-t6-2, 2026-12-15): eglinfo, es2_info, vulkaninfo, modetest, gcc, cc are all missing, so no EGL/Vulkan extension lists exist: EGL_ANDROID_native_fence_sync, VK_KHR_external_fence_fd, VK_KHR_external_semaphore_fd are not observable here (tools.txt). Not installed, per the read-only rule.
- observed (nanopc-t6-2, 2026-12-15): probe on renderD128 (python3 ctypes via stdin, source probe.py, nothing left on the board): GET_VERSION panthor 1.5.0 "Panthor DRM driver"; DRM_CAP_SYNCOBJ=1; DRM_CAP_SYNCOBJ_TIMELINE=1 (probe-output.txt).
- observed (nanopc-t6-2, 2026-12-15): one plain (unsignaled, never submitted) syncobj: SYNCOBJ_CREATE ok; SYNCOBJ_HANDLE_TO_FD with EXPORT_SYNC_FILE returned EINVAL; SYNCOBJ_DESTROY ok.
- observed (nanopc-t6-2, 2026-12-15): the probe was python3/ctypes, not a cross-built C binary (no cross compiler on the survey host, no gcc on the board); probe is not stored on the board.
- inferred: syncobj uAPI plus timeline are available on panthor, and SYNC_FILE is built in, so a panthor job's out-syncobj could be exported as a sync_file once a job has been submitted.
- inferred: EINVAL on the empty syncobj is the expected "no fence attached yet" result, not a missing feature; it shows nothing about a real GPU fence. Only a submitted job (needs Mesa panfrost/panvk EGL or Vulkan, or a hand-written PANTHOR_GROUP_SUBMIT) can attach one.
- inferred: this board has no userspace to produce a GPU job today (no Mesa, no libdrm, no compiler). Feasibility therefore depends on a stack brought in from outside (the yakogl runs show GL test binaries have been run here from elsewhere), or on raw panthor ioctls from drm-harness; neither was tried here.
- inferred: sw_sync and vgem remain absent (both unset in config), so panthor syncobj export is the only candidate producer-fence route on this board.
