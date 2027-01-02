# vkms: composed frame in every blender mode, observed 2027-01-02

**vkms is a virtual device. This page is not a hardware result**, and it never counts toward M1, M2 or M3. It says
nothing about any SoC's planes, scanout or timing. A CPU blend is not hardware composition.

Plan #506, item `vkms-modes`.

## What was checked

`crates/composition-drm/tests/vkms_compose.rs` presents an opaque 1024x768 base and a 256x256 overlay on a one-plane
lease, so the overlay has to be blended into the base's buffer. The CRC of that frame must equal the CRC of the same
picture rendered flat on the host with `composition_blend::blend`, and differ from the CRC of the base alone.
`DrmBlender::last_paths()` must name the mode, so a fallback fails the test (read from source).

| Mode | Overlay | Composed and flat CRC, dumb | Composed and flat CRC, DMA-BUF | Result |
| --- | --- | --- | --- | --- |
| `in-place` | premultiplied ARGB8888 | `0xb760ba75` | `0xb760ba75` | PASS |
| `shadow-s1` | premultiplied ARGB8888 | `0xb760ba75` | `0xb760ba75` | PASS |
| `shadow-s3` | premultiplied ARGB8888 | `0xb760ba75` | `0xb760ba75` | PASS |
| `direct` | opaque XRGB8888 | `0x4ce67bba` | `0x4ce67bba` | PASS |

The base alone gave `0x2c593714` in all eight cases (observed 2027-01-02).

## Command and set-up

Commit `bdb690ab2b8f` (observed 2027-01-02). The two variables are the ones
`sh scripts/ci-vkms-kernel.sh "$CONNECTED_DEPS_DIR/vkms-kernel"` printed:

```sh
VKMS_KERNEL="$CONNECTED_DEPS_DIR/vkms-kernel/bzImage" \
VKMS_MODULES="$CONNECTED_DEPS_DIR/vkms-kernel/modules/6.8.0-149-generic" \
VKMS_VM_TIMEOUT=1100 sh scripts/vkms-vm-test.sh
```

Exit status 0 (observed 2027-01-02).

| Item | Value | Tag |
| --- | --- | --- |
| VM kernel | Ubuntu `6.8.0-149-generic` with its own `vkms.ko`, pinned packages, sha256 sums OK | observed 2027-01-02 |
| QEMU | 8.2.2 (`1:8.2.2+ds-0ubuntu1.20`), Ubuntu package installed in the disposable task machine | observed 2027-01-02 |
| Acceleration | none (no `/dev/kvm`): software emulation | observed 2027-01-02 |
| vkms | loaded only inside the VM; never on the task machine or a farm node | observed 2027-01-02 |

## Verdict lines

From the run's output (observed 2027-01-02). The test-name prefix that the test runner prints before the first
`COMPOSE` line of each test is cut off; the lines of the other test programs are left out, except the summary lines.

```text
COMPOSE in-place DmaBuf: composed crc 0xb760ba75
COMPOSE in-place DmaBuf: flat crc 0xb760ba75
COMPOSE in-place DmaBuf: base-only crc 0x2c593714
COMPOSE in-place DmaBuf: PASS (vkms, not a hardware result)
COMPOSE in-place Dumb: composed crc 0xb760ba75
COMPOSE in-place Dumb: flat crc 0xb760ba75
COMPOSE in-place Dumb: base-only crc 0x2c593714
COMPOSE in-place Dumb: PASS (vkms, not a hardware result)
COMPOSE direct DmaBuf: composed crc 0x4ce67bba
COMPOSE direct DmaBuf: flat crc 0x4ce67bba
COMPOSE direct DmaBuf: base-only crc 0x2c593714
COMPOSE direct DmaBuf: PASS (vkms, not a hardware result)
COMPOSE direct Dumb: composed crc 0x4ce67bba
COMPOSE direct Dumb: flat crc 0x4ce67bba
COMPOSE direct Dumb: base-only crc 0x2c593714
COMPOSE direct Dumb: PASS (vkms, not a hardware result)
COMPOSE shadow-s1 DmaBuf: composed crc 0xb760ba75
COMPOSE shadow-s1 DmaBuf: flat crc 0xb760ba75
COMPOSE shadow-s1 DmaBuf: base-only crc 0x2c593714
COMPOSE shadow-s1 DmaBuf: PASS (vkms, not a hardware result)
COMPOSE shadow-s1 Dumb: composed crc 0xb760ba75
COMPOSE shadow-s1 Dumb: flat crc 0xb760ba75
COMPOSE shadow-s1 Dumb: base-only crc 0x2c593714
COMPOSE shadow-s1 Dumb: PASS (vkms, not a hardware result)
COMPOSE shadow-s3 DmaBuf: composed crc 0xb760ba75
COMPOSE shadow-s3 DmaBuf: flat crc 0xb760ba75
COMPOSE shadow-s3 DmaBuf: base-only crc 0x2c593714
COMPOSE shadow-s3 DmaBuf: PASS (vkms, not a hardware result)
COMPOSE shadow-s3 Dumb: composed crc 0xb760ba75
COMPOSE shadow-s3 Dumb: flat crc 0xb760ba75
COMPOSE shadow-s3 Dumb: base-only crc 0x2c593714
COMPOSE shadow-s3 Dumb: PASS (vkms, not a hardware result)
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 12.94s
--- exit 0: /opt/vkms_compose --ignored --test-threads=1 --nocapture
VERDICT twoplane: PASS 60 frames on two planes, 60 latched, 118 released, 0 late, driver vkms mode 1024x768@60.003Hz, swapz=off
VM_TEST_RESULT=0
(vkms is a virtual device: none of this is a hardware result)
VERDICT-EXAMPLE probe: PASS (exit 0)
VERDICT-EXAMPLE props: PASS (exit 0)
VERDICT-EXAMPLE kms_sweep: PASS (exit 0)
VERDICT-COMPOSE vkms_compose: PASS (exit 0)
```
