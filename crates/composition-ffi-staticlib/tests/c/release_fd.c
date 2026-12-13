/*
 * Release fences through the C interface: a C backend model whose
 * take_release_fd hook hands out a real descriptor (one end of a pipe), and
 * a C caller that takes it once per CE_EVENT_RELEASED and owns it.
 *
 * Host (Linux) only. Nothing here talks to a device, and nothing here says
 * how a real driver or sync_file behaves.
 *
 * Exit status 0 means every check passed.
 */
#define _POSIX_C_SOURCE 200809L

#include "composition_engine.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <unistd.h>

#define CHECK(cond) \
	do { \
		if (!(cond)) { \
			fprintf(stderr, "%s:%d: check failed: %s\n", __FILE__, __LINE__, #cond); \
			return 1; \
		} \
	} while (0)

enum { OUT = 3, PLANE = 21 };
enum { BUF_A = 1, BUF_B = 2, BUF_UNKNOWN = 99 };

struct fake_dc {
	bool pending;
	uint64_t pending_submission;
	uint32_t shadow;
	bool latched_event;
	uint64_t latched_submission;

	/* Release-fence hook. */
	int take_calls;
	uint32_t last_taken;
	ce_status take_status; /* CE_OK: give a pipe end */
	int32_t bad_fd;        /* returned with CE_OK when bad_fd_set */
	bool bad_fd_set;
	int32_t last_fd;
	void *seen_ctx;
};

static void fake_capabilities(void *ctx, ce_capabilities *out)
{
	(void)ctx;
	out->output_count = 1;
	out->outputs[0] = (ce_output_caps){ .id = OUT, .width = 640, .height = 480,
					    .refresh_mhz = 60000 };
	out->plane_count = 1;
	out->planes[0] = (ce_plane_caps){
		.id = PLANE, .kind = CE_PLANE_PRIMARY, .outputs = 1,
		.format_count = 1, .zpos_min = 0,
		.blend_modes = 1u << CE_BLEND_OPAQUE,
	};
	out->planes[0].formats[0] = (ce_format){ CE_MODIFIER_LINEAR, CE_FORMAT_XRGB8888 };
	out->replace_pending = 0;
}

static ce_status fake_check(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			    size_t count)
{
	(void)ctx;
	(void)frame;
	(void)assignments;
	return count <= 1 ? CE_OK : CE_ERR_BACKEND_REJECTED;
}

static ce_status fake_commit(void *ctx, uint64_t submission, const ce_frame *frame,
			     const ce_assignment *assignments, size_t count)
{
	struct fake_dc *dc = ctx;
	dc->shadow = count > 0 ? frame->layers[assignments[0].layer].buffer : 0;
	dc->pending = true;
	dc->pending_submission = submission;
	return CE_OK;
}

static bool fake_poll_event(void *ctx, ce_backend_event *out)
{
	struct fake_dc *dc = ctx;
	if (!dc->latched_event) {
		return false;
	}
	dc->latched_event = false;
	out->kind = CE_BACKEND_LATCHED;
	out->output = OUT;
	out->submission = dc->latched_submission;
	return true;
}

static void fake_vsync(struct fake_dc *dc)
{
	if (dc->pending) {
		dc->pending = false;
		dc->latched_event = true;
		dc->latched_submission = dc->pending_submission;
	}
}

/* Hands out the read end of a fresh pipe; the write end is closed here. */
static ce_status fake_take_release_fd(void *ctx, uint32_t buffer, int32_t *fd_out)
{
	struct fake_dc *dc = ctx;
	dc->take_calls++;
	dc->last_taken = buffer;
	dc->seen_ctx = ctx;
	if (dc->take_status != CE_OK) {
		return dc->take_status;
	}
	if (dc->bad_fd_set) {
		*fd_out = dc->bad_fd;
		return CE_OK;
	}
	int fds[2];
	if (pipe(fds) != 0) {
		return CE_ERR_BACKEND_PLATFORM;
	}
	close(fds[1]);
	*fd_out = fds[0];
	dc->last_fd = fds[0];
	return CE_OK;
}

static const ce_backend_ops ops = {
	.capabilities = fake_capabilities,
	.check = fake_check,
	.commit = fake_commit,
	.poll_event = fake_poll_event,
};

static const ce_release_fence_ops fence_ops = { .take_release_fd = fake_take_release_fd };

static const ce_buffer_info info_xrgb = { CE_MODIFIER_LINEAR, 640, 480, CE_FORMAT_XRGB8888 };

static ce_layer full_layer(uint32_t buffer)
{
	return (ce_layer){
		.buffer = buffer,
		.source = { 0, 0, 640, 480 },
		.destination = { 0, 0, 640, 480 },
		.z_order = 0,
		.alpha = CE_ALPHA_OPAQUE,
		.blend = CE_BLEND_OPAQUE,
		.transform = CE_TRANSFORM_NORMAL,
	};
}

static _Alignas(CE_ENGINE_ALIGN) unsigned char storage[CE_ENGINE_SIZE];

/* Number of open descriptors below 256: a cheap leak check. */
static int open_fds(void)
{
	int n = 0;
	for (int fd = 0; fd < 256; fd++) {
		if (fcntl(fd, F_GETFD) != -1) {
			n++;
		}
	}
	return n;
}

static bool fd_is_open(int fd)
{
	return fcntl(fd, F_GETFD) != -1;
}

/* Shows A then B (B's latch releases A); leaves the Released event for A
 * polled. Returns 0 on success. */
static int show_a_then_b(ce_engine *engine, struct fake_dc *dc, bool poll_release)
{
	ce_event event;
	ce_error_info info;
	uint64_t submission = 0;
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };

	CHECK(ce_register_buffer(engine, BUF_A, &info_xrgb) == CE_OK);
	CHECK(ce_register_buffer(engine, BUF_B, &info_xrgb) == CE_OK);
	CHECK(ce_finish_write(engine, BUF_A) == CE_OK);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	fake_vsync(dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED);
	CHECK(ce_poll_event(engine, &event) == 0);

	layer = full_layer(BUF_B);
	CHECK(ce_finish_write(engine, BUF_B) == CE_OK);
	CHECK(ce_present(engine, &frame, &submission, &info) == CE_OK);
	fake_vsync(dc);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_PRESENTED);
	if (poll_release) {
		CHECK(ce_poll_event(engine, &event) == 1);
		CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_A);
		CHECK(ce_poll_event(engine, &event) == 0);
	}
	return 0;
}

static ce_engine *new_engine(struct fake_dc *dc)
{
	return ce_engine_init(storage, sizeof(storage), &ops, dc);
}

/* The hook is registered; take after a Released event, once. */
static int test_success_then_second_take_fails(void)
{
	struct fake_dc dc = { 0 };
	ce_engine *engine = new_engine(&dc);
	CHECK(engine != NULL);
	CHECK(CE_SET_RELEASE_FENCE_OPS(engine, &fence_ops) == CE_OK);
	CHECK(show_a_then_b(engine, &dc, false) == 0);

	int before = open_fds();
	int32_t fd = 123;

	/* Before the Released event was polled: nothing to take, hook unused. */
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 0);

	ce_event event;
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_A);

	/* B is on screen, never released: still nothing. */
	fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_B, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 0);

	fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_OK);
	CHECK(fd >= 0);
	CHECK(dc.take_calls == 1 && dc.last_taken == BUF_A);
	CHECK(dc.seen_ctx == &dc);
	CHECK(fd == dc.last_fd);
	CHECK(fd_is_open(fd));
	CHECK(open_fds() == before + 1);

	/* A second take fails, without calling the hook, and gives no fd. */
	int32_t second = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_A, &second) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(second == -1);
	CHECK(dc.take_calls == 1);
	CHECK(open_fds() == before + 1);

	/* The caller owns the descriptor: it can close it, and only it. */
	CHECK(close(fd) == 0);
	CHECK(!fd_is_open(fd));
	CHECK(open_fds() == before);

	/* Removing the hook: the next release has no fence to give. */
	CHECK(ce_set_release_fence_ops(engine, NULL, 0) == CE_OK);
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 1);
	return 0;
}

/* Releasing again re-arms the take. */
static int test_next_release_rearms(void)
{
	struct fake_dc dc = { 0 };
	ce_engine *engine = new_engine(&dc);
	CHECK(engine != NULL);
	CHECK(CE_SET_RELEASE_FENCE_OPS(engine, &fence_ops) == CE_OK);
	CHECK(show_a_then_b(engine, &dc, true) == 0);

	int before = open_fds();
	int32_t fd = -1;
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_OK);
	CHECK(fd >= 0 && fd_is_open(fd));
	CHECK(close(fd) == 0);

	/* Show A again: B is released this time. */
	ce_event event;
	ce_error_info info;
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };
	CHECK(ce_begin_write(engine, BUF_A) == CE_OK);
	CHECK(ce_finish_write(engine, BUF_A) == CE_OK);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1 && event.kind == CE_EVENT_PRESENTED);
	CHECK(ce_poll_event(engine, &event) == 1);
	CHECK(event.kind == CE_EVENT_RELEASED && event.buffer == BUF_B);
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(ce_buffer_release_fd(engine, BUF_B, &fd) == CE_OK);
	CHECK(fd >= 0 && fd_is_open(fd));
	CHECK(dc.take_calls == 2 && dc.last_taken == BUF_B);
	CHECK(close(fd) == 0);
	CHECK(open_fds() == before);
	return 0;
}

static int test_argument_errors(void)
{
	struct fake_dc dc = { 0 };
	ce_engine *engine = new_engine(&dc);
	CHECK(engine != NULL);
	CHECK(CE_SET_RELEASE_FENCE_OPS(engine, &fence_ops) == CE_OK);
	CHECK(show_a_then_b(engine, &dc, true) == 0);

	int32_t fd = 123;
	CHECK(ce_buffer_release_fd(NULL, BUF_A, &fd) == CE_ERR_INVALID_ARGUMENT);
	CHECK(fd == -1); /* *fd_out is -1 on every error */
	CHECK(ce_buffer_release_fd(engine, BUF_A, NULL) == CE_ERR_INVALID_ARGUMENT);

	/* Unknown buffer: its own code, and -1 in *fd_out. */
	fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_UNKNOWN, &fd) == CE_ERR_UNKNOWN_BUFFER);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 0);

	/* The failed calls did not consume the pending release. */
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_OK);
	CHECK(fd >= 0);
	CHECK(close(fd) == 0);
	return 0;
}

static int test_no_hooks(void)
{
	struct fake_dc dc = { 0 };
	ce_engine *engine = new_engine(&dc);
	CHECK(engine != NULL);
	CHECK(show_a_then_b(engine, &dc, true) == 0);

	int before = open_fds();
	int32_t fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 0);
	CHECK(open_fds() == before);
	/* Unknown buffer is still told apart. */
	CHECK(ce_buffer_release_fd(engine, BUF_UNKNOWN, &fd) == CE_ERR_UNKNOWN_BUFFER);
	return 0;
}

static int test_registration_checks(void)
{
	struct fake_dc dc = { 0 };
	ce_engine *engine = new_engine(&dc);
	CHECK(engine != NULL);

	CHECK(ce_set_release_fence_ops(NULL, &fence_ops, sizeof(fence_ops)) ==
	      CE_ERR_INVALID_ARGUMENT);
	/* Wrong sizes, smaller and larger, are refused and register nothing. */
	CHECK(ce_set_release_fence_ops(engine, &fence_ops, sizeof(fence_ops) - 1) ==
	      CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_set_release_fence_ops(engine, &fence_ops, sizeof(fence_ops) + 1) ==
	      CE_ERR_INVALID_ARGUMENT);
	CHECK(ce_set_release_fence_ops(engine, &fence_ops, 0) == CE_ERR_INVALID_ARGUMENT);
	const ce_release_fence_ops no_take = { .take_release_fd = NULL };
	CHECK(CE_SET_RELEASE_FENCE_OPS(engine, &no_take) == CE_ERR_INVALID_ARGUMENT);

	CHECK(show_a_then_b(engine, &dc, true) == 0);
	int32_t fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 0);

	/* A valid registration after the refused ones works for the pending release. */
	CHECK(CE_SET_RELEASE_FENCE_OPS(engine, &fence_ops) == CE_OK);
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_OK);
	CHECK(fd >= 0);
	CHECK(close(fd) == 0);
	return 0;
}

/* The hook has no fence: its code comes back unchanged, and it is not retried. */
static int test_hook_without_fence(void)
{
	struct fake_dc dc = { .take_status = CE_ERR_NO_RELEASE_FENCE };
	ce_engine *engine = new_engine(&dc);
	CHECK(engine != NULL);
	CHECK(CE_SET_RELEASE_FENCE_OPS(engine, &fence_ops) == CE_OK);
	CHECK(show_a_then_b(engine, &dc, true) == 0);

	int before = open_fds();
	int32_t fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 1);
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_NO_RELEASE_FENCE);
	CHECK(dc.take_calls == 1);
	CHECK(open_fds() == before);
	return 0;
}

/* A hook that fails with another code, or reports success with no fd. */
static int test_hook_failures(void)
{
	struct fake_dc dc = { .take_status = CE_ERR_BACKEND_BUSY };
	ce_engine *engine = new_engine(&dc);
	CHECK(engine != NULL);
	CHECK(CE_SET_RELEASE_FENCE_OPS(engine, &fence_ops) == CE_OK);
	CHECK(show_a_then_b(engine, &dc, true) == 0);

	int32_t fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_A, &fd) == CE_ERR_BACKEND_BUSY);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 1);

	/* CE_OK with a negative descriptor is a backend defect, not a fence. */
	ce_event event;
	ce_error_info info;
	ce_layer layer = full_layer(BUF_A);
	ce_frame frame = { .layers = &layer, .layer_count = 1, .output = OUT };
	dc.take_status = CE_OK;
	dc.bad_fd_set = true;
	dc.bad_fd = -1;
	CHECK(ce_begin_write(engine, BUF_A) == CE_OK);
	CHECK(ce_finish_write(engine, BUF_A) == CE_OK);
	CHECK(ce_present(engine, &frame, NULL, &info) == CE_OK);
	fake_vsync(&dc);
	CHECK(ce_poll_event(engine, &event) == 1 && event.kind == CE_EVENT_PRESENTED);
	CHECK(ce_poll_event(engine, &event) == 1 && event.kind == CE_EVENT_RELEASED);
	fd = 123;
	CHECK(ce_buffer_release_fd(engine, BUF_B, &fd) == CE_ERR_BACKEND_PLATFORM);
	CHECK(fd == -1);
	CHECK(dc.take_calls == 2);
	return 0;
}

int main(void)
{
	CHECK(CE_ABI_CHECK());
	CHECK(CE_ABI_CHECK_ADVISE());
	if (test_success_then_second_take_fails() != 0 || test_next_release_rearms() != 0 ||
	    test_argument_errors() != 0 || test_no_hooks() != 0 ||
	    test_registration_checks() != 0 || test_hook_without_fence() != 0 ||
	    test_hook_failures() != 0) {
		return 1;
	}
	puts("ok");
	return 0;
}
