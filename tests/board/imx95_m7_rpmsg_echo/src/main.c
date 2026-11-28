/*
 * SPDX-License-Identifier: Apache-2.0
 *
 * i.MX95 Cortex-M7 rpmsg echo.
 *
 * Prints one "M7R: ready" line on the console UART, announces the rpmsg
 * endpoint "rpmsg-tty" (name service) and echoes every complete line it
 * receives back as "M7R: echo <line>". The set-up follows upstream Zephyr's
 * samples/subsys/ipc/openamp_rsc_table/src/main_remote.c.
 *
 * Not run on hardware.
 */

#include <stdint.h>
#include <string.h>

#include <zephyr/device.h>
#include <zephyr/devicetree.h>
#include <zephyr/drivers/ipm.h>
#include <zephyr/kernel.h>
#include <zephyr/sys/printk.h>
#include <zephyr/sys/util.h>

#include <openamp/open_amp.h>
#include <metal/io.h>
#include <metal/sys.h>
#include <addr_translation.h>
#include <resource_table.h>

#define EPT_NAME   "rpmsg-tty"
#define ECHO_TAG   "M7R: echo "
#define LINE_MAX_B 400

#if CONFIG_IPM_MAX_DATA_SIZE > 0
#define IPM_SEND(dev, w, id, d, s) ipm_send(dev, w, id, d, s)
#else
#define IPM_SEND(dev, w, id, d, s) ipm_send(dev, w, id, NULL, 0)
#endif

#define SHM_NODE       DT_CHOSEN(zephyr_ipc_shm)
#define SHM_START_ADDR DT_REG_ADDR(SHM_NODE)
#define SHM_SIZE       DT_REG_SIZE(SHM_NODE)

static const struct device *const ipm_handle = DEVICE_DT_GET(DT_CHOSEN(zephyr_ipc));

static metal_phys_addr_t shm_physmap = SHM_START_ADDR;
static metal_phys_addr_t rsc_tab_physmap;
static struct metal_io_region shm_io;
static struct metal_io_region rsc_io;
static struct rpmsg_virtio_device rvdev;
static struct rpmsg_endpoint ept;
static void *rsc_table;

/* Line assembly: a line may arrive split over several rpmsg messages. */
static char line[LINE_MAX_B];
static size_t line_len;

static K_SEM_DEFINE(ipm_sem, 0, 1);

static void ipm_callback(const struct device *dev, void *context, uint32_t id,
			 volatile void *data)
{
	ARG_UNUSED(dev);
	ARG_UNUSED(context);
	ARG_UNUSED(id);
	ARG_UNUSED(data);

	k_sem_give(&ipm_sem);
}

static int mailbox_notify(void *priv, uint32_t id)
{
	ARG_UNUSED(priv);

	IPM_SEND(ipm_handle, 0, id, &id, sizeof(id));
	return 0;
}

static void new_service_cb(struct rpmsg_device *rdev, const char *name, uint32_t src)
{
	ARG_UNUSED(rdev);

	printk("M7R: error: unexpected name service \"%s\" from 0x%x\n", name, src);
}

/* Send "M7R: echo <line>\n" (line without its newline). */
static void echo_line(struct rpmsg_endpoint *e)
{
	static char out[sizeof(ECHO_TAG) + LINE_MAX_B + 1];
	size_t n = sizeof(ECHO_TAG) - 1;
	int ret;

	memcpy(out, ECHO_TAG, n);
	memcpy(&out[n], line, line_len);
	n += line_len;
	out[n++] = '\n';

	ret = rpmsg_send(e, out, (int)n);
	if (ret < 0) {
		printk("M7R: error: rpmsg_send failed: %d\n", ret);
	}
	line_len = 0;
}

/*
 * Runs in the main thread (from rproc_virtio_notified()), so sending here is
 * allowed. A line longer than LINE_MAX_B is echoed in pieces.
 */
static int ept_cb(struct rpmsg_endpoint *e, void *data, size_t len, uint32_t src, void *priv)
{
	const char *p = data;

	ARG_UNUSED(src);
	ARG_UNUSED(priv);

	for (size_t i = 0; i < len; i++) {
		if (p[i] == '\r') {
			continue;
		}
		if (p[i] == '\n') {
			echo_line(e);
			continue;
		}
		line[line_len++] = p[i];
		if (line_len == sizeof(line)) {
			echo_line(e);
		}
	}

	return RPMSG_SUCCESS;
}

static int rpmsg_start(void)
{
	struct metal_init_params metal_params = METAL_INIT_DEFAULTS;
	struct fw_rsc_vdev_vring *vring;
	struct virtio_device *vdev;
	struct rpmsg_device *rpdev;
	int rsc_size;
	int ret;

	ret = metal_init(&metal_params);
	if (ret != 0) {
		printk("M7R: error: metal_init failed: %d\n", ret);
		return ret;
	}

	metal_io_init(&shm_io, (void *)SHM_START_ADDR, &shm_physmap, SHM_SIZE, -1, 0,
		      addr_translation_get_ops(shm_physmap));

	rsc_table_get(&rsc_table, &rsc_size);
	rsc_tab_physmap = (uintptr_t)rsc_table;
	metal_io_init(&rsc_io, rsc_table, &rsc_tab_physmap, rsc_size, -1, 0, NULL);

	if (!device_is_ready(ipm_handle)) {
		printk("M7R: error: IPM device not ready\n");
		return -ENODEV;
	}
	ipm_register_callback(ipm_handle, ipm_callback, NULL);
	ret = ipm_set_enabled(ipm_handle, 1);
	if (ret != 0) {
		printk("M7R: error: ipm_set_enabled failed: %d\n", ret);
		return ret;
	}

	vdev = rproc_virtio_create_vdev(VIRTIO_DEV_DEVICE, VDEV_ID, rsc_table_to_vdev(rsc_table),
					&rsc_io, NULL, mailbox_notify, NULL);
	if (vdev == NULL) {
		printk("M7R: error: rproc_virtio_create_vdev failed\n");
		return -ENOMEM;
	}

	rproc_virtio_wait_remote_ready(vdev);

	vring = rsc_table_get_vring0(rsc_table);
	ret = rproc_virtio_init_vring(vdev, 0, vring->notifyid, (void *)vring->da, &rsc_io,
				      vring->num, vring->align);
	if (ret == 0) {
		vring = rsc_table_get_vring1(rsc_table);
		ret = rproc_virtio_init_vring(vdev, 1, vring->notifyid, (void *)vring->da,
					      &rsc_io, vring->num, vring->align);
	}
	if (ret == 0) {
		ret = rpmsg_init_vdev(&rvdev, vdev, new_service_cb, &shm_io, NULL);
	}
	if (ret != 0) {
		printk("M7R: error: vring/rpmsg init failed: %d\n", ret);
		rproc_virtio_remove_vdev(vdev);
		return ret;
	}

	rpdev = rpmsg_virtio_get_rpmsg_device(&rvdev);
	ret = rpmsg_create_ept(&ept, rpdev, EPT_NAME, RPMSG_ADDR_ANY, RPMSG_ADDR_ANY, ept_cb,
			       NULL);
	if (ret != 0) {
		printk("M7R: error: rpmsg_create_ept failed: %d\n", ret);
	}
	return ret;
}

int main(void)
{
	printk("M7R: ready\n");

	if (rpmsg_start() != 0) {
		return 0;
	}

	for (;;) {
		k_sem_take(&ipm_sem, K_FOREVER);
		rproc_virtio_notified(rvdev.vdev, VRING1_ID);
	}
	return 0;
}
