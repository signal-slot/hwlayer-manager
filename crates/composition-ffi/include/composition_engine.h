/*
 * C interface of the hardware composition engine.
 *
 * The engine plans which hardware plane shows which layer and tracks when a
 * buffer may be reused. It never touches hardware itself: the program gives
 * it a backend, a table of four functions that describe and drive the
 * display controller.
 *
 * Nothing here allocates. The caller provides the storage for the engine.
 * The engine is not thread safe: call it from one context, or lock.
 *
 * This header is written by hand and must match crates/composition-ffi/src.
 * ce_abi_check() verifies the structure sizes at run time.
 */
#ifndef COMPOSITION_ENGINE_H_
#define COMPOSITION_ENGINE_H_

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define CE_MAX_OUTPUTS 4
#define CE_MAX_PLANES 16
#define CE_MAX_LAYERS 16
#define CE_MAX_FORMATS 32
#define CE_MAX_BUFFERS 64
#define CE_MAX_RESOURCE_GROUPS 8

/* Storage for one engine: CE_ENGINE_SIZE bytes aligned to CE_ENGINE_ALIGN. */
#define CE_ENGINE_SIZE 28672
#define CE_ENGINE_ALIGN 8

/* DRM-style FourCC pixel formats. */
#define CE_FOURCC(a, b, c, d) \
	((uint32_t)(a) | ((uint32_t)(b) << 8) | ((uint32_t)(c) << 16) | ((uint32_t)(d) << 24))
#define CE_FORMAT_RGB565 CE_FOURCC('R', 'G', '1', '6')
#define CE_FORMAT_XRGB8888 CE_FOURCC('X', 'R', '2', '4')
#define CE_FORMAT_ARGB8888 CE_FOURCC('A', 'R', '2', '4')
#define CE_FORMAT_NV12 CE_FOURCC('N', 'V', '1', '2')
#define CE_MODIFIER_LINEAR 0ULL

#define CE_ALPHA_OPAQUE 0xFFFF

/* Status codes. Zero is success, everything else is negative. */
typedef int32_t ce_status;
#define CE_OK 0
#define CE_ERR_INVALID_ARGUMENT (-1)
/* The frame cannot be mapped onto the hardware. */
#define CE_ERR_UNKNOWN_OUTPUT (-10)
#define CE_ERR_TOO_MANY_LAYERS (-11)
#define CE_ERR_UNKNOWN_BUFFER (-12)
#define CE_ERR_INVALID_SOURCE (-13)
#define CE_ERR_INVALID_DESTINATION (-14)
#define CE_ERR_NO_PLANE (-15)
#define CE_ERR_BACKEND_REJECTED (-16)
#define CE_ERR_SEARCH_LIMIT (-17)
#define CE_ERR_CANNOT_CLIP (-18)
/* ce_advise: no plane takes the composition target on this output. */
#define CE_ERR_NO_COMPOSE_PLANE (-19)
/* The buffer or submission lifecycle forbids the operation. */
#define CE_ERR_DUPLICATE_BUFFER (-30)
#define CE_ERR_BUFFER_TABLE_FULL (-31)
#define CE_ERR_BUFFER_IN_USE (-32)
#define CE_ERR_BUFFER_NOT_READY (-33)
#define CE_ERR_BUFFER_NOT_WRITABLE (-34)
#define CE_ERR_BUSY (-35)
#define CE_ERR_TOO_MANY_OUTPUTS (-36)
#define CE_ERR_TOO_MANY_BUFFERS (-37)
#define CE_ERR_EVENT_QUEUE_FULL (-38)
#define CE_ERR_UNEXPECTED_LATCH (-39)
#define CE_ERR_NO_RELEASE_FENCE (-40) /* ce_buffer_release_fd: no fence to hand over */
/* The backend failed. */
#define CE_ERR_BACKEND_BUSY (-50)
#define CE_ERR_DEVICE_LOST (-51)
#define CE_ERR_BACKEND_PLATFORM (-52)
#define CE_ERR_BACKEND_UNKNOWN_BUFFER (-53)

/* Why no plane could take a layer (ce_error_info.reasons, a bit set). */
#define CE_REJECT_OUTPUT (1u << 0)
#define CE_REJECT_FORMAT (1u << 1)
#define CE_REJECT_SCALING (1u << 2)
#define CE_REJECT_SOURCE_SIZE (1u << 3)
#define CE_REJECT_ALPHA (1u << 4)
#define CE_REJECT_BLEND (1u << 5)
#define CE_REJECT_TRANSFORM (1u << 6)
#define CE_REJECT_FULL_OUTPUT (1u << 7)
#define CE_REJECT_Z_ORDER (1u << 8)
#define CE_REJECT_RESOURCE (1u << 9)
#define CE_REJECT_IN_USE (1u << 10)

/* Values of ce_layer.blend: opaque, premultiplied alpha, coverage. Other values are refused. */
enum { CE_BLEND_OPAQUE = 0, CE_BLEND_PREMULTIPLIED = 1, CE_BLEND_COVERAGE = 2 };
/* Values of ce_layer.transform: rotations by 90 degree steps and flips. Other values are refused. */
enum {
	CE_TRANSFORM_NORMAL = 0,
	CE_TRANSFORM_ROTATE_90 = 1,
	CE_TRANSFORM_ROTATE_180 = 2,
	CE_TRANSFORM_ROTATE_270 = 3,
	CE_TRANSFORM_FLIP_H = 4,
	CE_TRANSFORM_FLIP_V = 5,
};
/* Values of ce_plane_caps.kind. A plane reporting any other kind is kept in the list but is unusable. */
enum { CE_PLANE_PRIMARY = 0, CE_PLANE_OVERLAY = 1, CE_PLANE_CURSOR = 2 };

/* Layer traits that consume a shared resource (ce_resource_group.consumers). */
#define CE_TRAIT_ANY (1u << 0)
#define CE_TRAIT_SCALED_H (1u << 1)
#define CE_TRAIT_SCALED_V (1u << 2)
#define CE_TRAIT_YUV (1u << 3)

/* A rectangle: origin x, y (may be negative) and size in pixels. */
typedef struct ce_rect {
	int32_t x;
	int32_t y;
	uint32_t width;
	uint32_t height;
} ce_rect;

/* Immutable description of a registered buffer. */
typedef struct ce_buffer_info {
	uint64_t modifier;
	uint32_t width;
	uint32_t height;
	uint32_t format;
} ce_buffer_info;

/* One layer of a frame: a buffer region shown in an output region. */
typedef struct ce_layer {
	uint32_t buffer;
	ce_rect source;      /* in buffer pixels */
	ce_rect destination; /* in output pixels; clipped to the output */
	int32_t z_order;     /* larger is closer to the viewer */
	uint16_t alpha;      /* CE_ALPHA_OPAQUE for none */
	uint8_t blend;       /* CE_BLEND_* */
	uint8_t transform;   /* CE_TRANSFORM_* */
} ce_layer;

/* The complete content of one output. No layers blanks it. */
typedef struct ce_frame {
	const ce_layer *layers;
	size_t layer_count;
	uint32_t output;
} ce_frame;

/*
 * One layer placed on one plane, as decided by the engine.
 *
 * Program source and destination from here, not from the layer: they are
 * the layer's rectangles after clipping to the output. A layer entirely off
 * the output has no assignment.
 */
typedef struct ce_assignment {
	uint32_t layer;       /* index into ce_frame.layers */
	uint32_t plane;       /* ce_plane_caps.id */
	uint32_t plane_index; /* index into ce_capabilities.planes */
	int32_t zpos;         /* stacking position to program */
	ce_rect source;
	ce_rect destination;
} ce_assignment;

/* A pixel format with its modifier, as supported by a plane. */
typedef struct ce_format {
	uint64_t modifier;
	uint32_t format;
} ce_format;

/*
 * What one plane can do. Entries the engine cannot interpret are dropped or
 * make the plane unusable, never widened.
 */
typedef struct ce_plane_caps {
	ce_format formats[CE_MAX_FORMATS];
	uint32_t format_count;
	uint32_t id;
	uint32_t outputs;           /* bit mask over ce_capabilities.outputs */
	uint32_t max_upscale;       /* 16.16 fixed point; used if can_scale */
	uint32_t max_downscale;     /* 16.16 fixed point; used if can_scale */
	uint32_t max_source_width;  /* 0: unlimited */
	uint32_t max_source_height; /* 0: unlimited */
	int32_t zpos_min;           /* the fixed position if !zpos_mutable */
	int32_t zpos_max;
	uint8_t kind;               /* CE_PLANE_* */
	uint8_t can_scale;
	uint8_t plane_alpha;
	uint8_t blend_modes;        /* bit mask: 1 << CE_BLEND_* */
	uint8_t transforms;         /* bit mask: 1 << CE_TRANSFORM_* */
	uint8_t zpos_mutable;
	uint8_t full_output_only;
} ce_plane_caps;

/* One output (display) and its size in pixels. */
typedef struct ce_output_caps {
	uint32_t id;
	uint32_t width;
	uint32_t height;
	uint32_t refresh_mhz; /* 0: unknown */
} ce_output_caps;

/* A resource shared by planes; see CE_TRAIT_*. */
typedef struct ce_resource_group {
	uint32_t planes; /* bit mask over ce_capabilities.planes */
	uint8_t consumers;
	uint8_t capacity;
} ce_resource_group;

/* What the display controller can do. Report only what really works. */
typedef struct ce_capabilities {
	ce_plane_caps planes[CE_MAX_PLANES];
	ce_output_caps outputs[CE_MAX_OUTPUTS];
	ce_resource_group groups[CE_MAX_RESOURCE_GROUPS];
	uint32_t plane_count;
	uint32_t output_count;
	uint32_t group_count;
	/* Nonzero if a commit may replace one that is not latched yet. */
	uint8_t replace_pending;
} ce_capabilities;

/* Values of ce_backend_event.kind. Other values are skipped by the engine. */
enum {
	CE_BACKEND_LATCHED = 0,              /* output, submission */
	CE_BACKEND_DEVICE_LOST = 1,
	CE_BACKEND_CAPABILITIES_CHANGED = 2,
};

/* An event reported by the backend's poll_event callback. */
typedef struct ce_backend_event {
	uint64_t submission;
	uint32_t output;
	uint8_t kind;
} ce_backend_event;

/*
 * The display backend. All functions are called with the ctx pointer given
 * to ce_engine_init, from within engine calls only.
 *
 * check and commit return CE_OK, or one of CE_ERR_BACKEND_REJECTED (this
 * assignment does not work, another might), CE_ERR_BACKEND_BUSY,
 * CE_ERR_DEVICE_LOST, CE_ERR_BACKEND_UNKNOWN_BUFFER. Any other value is
 * passed on as a platform error.
 */
typedef struct ce_backend_ops {
	/* Fill *out, which is zeroed beforehand. */
	void (*capabilities)(void *ctx, ce_capabilities *out);
	/* Would the hardware take this? Must not change the display. */
	ce_status (*check)(void *ctx, const ce_frame *frame, const ce_assignment *assignments,
			   size_t count);
	/*
	 * Program the frame. Success means accepted, not shown: report
	 * CE_BACKEND_LATCHED with the same submission once the hardware has
	 * latched it. A commit replaced before its latch must never be
	 * reported as latched, unless the hardware latched it before this
	 * commit took it over (a vertical blank while the new frame was being
	 * written): that latch must be ready for poll_event by the time
	 * commit returns, and the engine records it before the new frame.
	 * The new frame's own latch may be reported as soon as it happened.
	 */
	ce_status (*commit)(void *ctx, uint64_t submission, const ce_frame *frame,
			    const ce_assignment *assignments, size_t count);
	/* Store the next event in *out and return true, or return false. */
	bool (*poll_event)(void *ctx, ce_backend_event *out);
} ce_backend_ops;

/* Return values of ce_buffer_state. */
enum {
	CE_BUFFER_UNKNOWN = -1, /* not registered, or engine is NULL */
	CE_BUFFER_WRITABLE = 0,  /* the producer may draw */
	CE_BUFFER_READY = 1,     /* complete and idle */
	CE_BUFFER_SUBMITTED = 2, /* accepted, not latched yet */
	CE_BUFFER_SCANNING = 3,  /* on screen */
};

/* Values of ce_event.kind, as returned by ce_poll_event. */
enum {
	CE_EVENT_PRESENTED = 0,            /* output, submission: now on screen */
	CE_EVENT_DROPPED = 1,              /* output, submission: never shown */
	CE_EVENT_RELEASED = 2,             /* buffer: may be reused */
	/*
	 * The device is gone. Reported last. The events before it, in this
	 * order: CE_EVENT_DROPPED for each pending submission, if any; then,
	 * output by output, CE_EVENT_RELEASED for the buffers of that
	 * output's pending submission, then for those it had on screen,
	 * whether or not a frame was pending. A buffer in more than one of
	 * these, on one output or several, is released once. No
	 * CE_EVENT_PRESENTED is reported. Every buffer that was pending or on
	 * screen ends in CE_BUFFER_READY; one being drawn stays
	 * CE_BUFFER_WRITABLE. With nothing pending and nothing on screen, only
	 * this event is reported.
	 */
	CE_EVENT_DEVICE_LOST = 3,
	/*
	 * The backend's capabilities changed and the engine re-read them. It
	 * carries no output, submission or buffer. It does not invalidate a
	 * pending submission: that submission still latches and is reported
	 * as CE_EVENT_PRESENTED in queue order. Later calls plan against the
	 * new capabilities.
	 */
	CE_EVENT_CAPABILITIES_CHANGED = 4,
	/*
	 * output, submission: no latch within the time set by
	 * ce_set_latch_timeout. Reported once. The submission stays pending
	 * and its buffers stay in use; recovery is up to the caller.
	 */
	CE_EVENT_LATCH_TIMEOUT = 5,
};

/* An event from ce_poll_event; the fields each kind sets are listed at CE_EVENT_*, the others are zero. */
typedef struct ce_event {
	uint64_t submission;
	uint32_t output;
	uint32_t buffer;
	uint8_t kind;
} ce_event;

/*
 * Details of the last failure of a call that takes one. In ce_advise the pointer
 * may be NULL; when given, status equals the return value.
 */
typedef struct ce_error_info {
	ce_status status;
	uint32_t layer;   /* layer index, for layer-related plan errors */
	uint32_t reasons; /* CE_REJECT_*, for CE_ERR_NO_PLANE */
	uint32_t buffer;  /* buffer id, for buffer-related errors */
	int32_t platform; /* backend code, for CE_ERR_BACKEND_PLATFORM */
} ce_error_info;

/* The engine; opaque. Its storage is provided by the caller to ce_engine_init. */
typedef struct ce_engine ce_engine;

/*
 * Returns true if this header and the library agree on structure sizes.
 * Call it once at start-up with CE_ABI_CHECK().
 */
bool ce_abi_check(size_t capabilities, size_t layer, size_t frame, size_t event,
		  size_t backend_ops, size_t assignment, size_t engine_size);
#define CE_ABI_CHECK() \
	ce_abi_check(sizeof(ce_capabilities), sizeof(ce_layer), sizeof(ce_frame), \
		     sizeof(ce_event), sizeof(ce_backend_ops), sizeof(ce_assignment), \
		     CE_ENGINE_SIZE)

/*
 * Creates an engine in caller-provided storage of at least CE_ENGINE_SIZE
 * bytes aligned to CE_ENGINE_ALIGN. The arguments are checked before the
 * storage is touched: returns NULL if storage, ops or ctx is NULL, if size
 * is less than CE_ENGINE_SIZE, or if storage is not aligned to
 * CE_ENGINE_ALIGN. ctx must not be NULL; pass any non-NULL pointer if the
 * backend keeps no state. *ops is copied; ctx must
 * stay valid for the life of the engine. There is nothing to destroy.
 */
ce_engine *ce_engine_init(void *storage, size_t size, const ce_backend_ops *ops, void *ctx);

/* Registers a buffer. It starts out writable. */
ce_status ce_register_buffer(ce_engine *engine, uint32_t buffer, const ce_buffer_info *info);
/* Removes a buffer that is neither submitted nor on screen. */
ce_status ce_unregister_buffer(ce_engine *engine, uint32_t buffer);
/* Hands an idle buffer to the producer. Fails while it is in use. */
ce_status ce_begin_write(ce_engine *engine, uint32_t buffer);
/* The producer finished drawing: the buffer may be shown. */
ce_status ce_finish_write(ce_engine *engine, uint32_t buffer);
/* CE_BUFFER_* */
int32_t ce_buffer_state(const ce_engine *engine, uint32_t buffer);

/*
 * Plans and submits a frame. On success *submission (if not NULL) receives
 * its identifier; CE_EVENT_PRESENTED follows once it is on screen. On
 * failure nothing changed and *info (if not NULL) says why. While a frame
 * is pending on the output (accepted, its latch not yet reported by the
 * backend) and the backend cannot replace it (replace_pending is 0), it
 * fails with CE_ERR_BUSY; a buffer the frame shows that is being drawn gives
 * CE_ERR_BUFFER_NOT_READY all the same.
 */
ce_status ce_present(ce_engine *engine, const ce_frame *frame, uint64_t *submission,
		     ce_error_info *info);

/*
 * Takes the next event. Returns 1 and fills *event, 0 if there is none, or
 * a negative status if the backend reported something inconsistent.
 * Call it regularly: the engine only learns about latches here.
 *
 * On a device loss the events come in the order documented at
 * CE_EVENT_DEVICE_LOST, with CE_EVENT_DEVICE_LOST last. A
 * CE_EVENT_CAPABILITIES_CHANGED leaves a pending submission valid.
 */
int32_t ce_poll_event(ce_engine *engine, ce_event *event);

/*
 * The engine has no clock. To have overdue latches reported, set a timeout
 * (in ticks of your choice, 0 turns it off) and tell the engine the time
 * regularly, typically before ce_poll_event. Time must not go backwards.
 */
ce_status ce_set_latch_timeout(ce_engine *engine, uint64_t ticks);
/* Tells the engine the current time in ticks. Returns CE_ERR_INVALID_ARGUMENT if engine is NULL. */
ce_status ce_advance_time(ce_engine *engine, uint64_t now);

/*
 * Readiness tokens, for buffers handed over before their content is
 * complete (a GPU job, a DMA transfer, a camera frame still writing).
 *
 * A token is an opaque, nonzero uint64_t chosen by the producer-side glue
 * and meaningful only to the backend that waits for it: a sync_file fd
 * number on Linux, an index into a flag table on an MCU. The library copies
 * it and compares it for equality; it never interprets, duplicates or
 * closes it. Several buffers may share one token.
 *
 * Ownership: whatever the token names stays owned by the caller. It must
 * stay valid while ce_buffer_readiness reports CE_READINESS_PENDING for a
 * buffer finished with it; a backend that needs it longer (a submission
 * still waiting) takes its own reference in set_readiness and drops it in
 * clear_readiness or readiness_failed.
 *
 * While a buffer's token is pending, ce_present refuses a frame that shows
 * it with CE_ERR_BUFFER_NOT_READY, unless the backend registered readiness
 * hooks (ce_set_readiness_ops): the backend is then given the token and
 * waits for it itself. The pending state ends when ce_readiness_signalled
 * reports the token, when a waiting backend latches a submission showing
 * the buffer, or when the buffer is written again or unregistered. After
 * ce_readiness_failed or the readiness timeout the buffer is refused with
 * CE_ERR_BUFFER_NOT_READY until written again, and a submission a waiting
 * backend still holds for it is reported as CE_EVENT_DROPPED (its buffers
 * as CE_EVENT_RELEASED). A signal after a failure changes nothing.
 * Callers that never use tokens see no change.
 */

/* ce_buffer_readiness */
enum {
	CE_READINESS_NONE = 0,      /* no token, or it signalled */
	CE_READINESS_PENDING = 1,   /* complete once the token signals */
	CE_READINESS_FAILED = 2,    /* ce_readiness_failed reported the token */
	CE_READINESS_TIMED_OUT = 3, /* no signal within ce_set_readiness_timeout */
};

/*
 * The producer handed the buffer over; its content is complete once token
 * signals. As ce_finish_write otherwise. Token 0 is refused with
 * CE_ERR_INVALID_ARGUMENT: use ce_finish_write for complete content.
 */
ce_status ce_finish_write_ready(ce_engine *engine, uint32_t buffer, uint64_t token);
/*
 * CE_READINESS_*, with the token in *token (if not NULL) unless
 * CE_READINESS_NONE; -1 if the buffer is not registered. ce_buffer_state
 * says CE_BUFFER_READY for a pending buffer; this tells the difference.
 */
int32_t ce_buffer_readiness(const ce_engine *engine, uint32_t buffer, uint64_t *token);
/*
 * token signalled: every buffer pending on it is ready. Returns how many
 * there were (0: unknown, already signalled, failed or timed out; nothing
 * changes), or a negative status (CE_ERR_INVALID_ARGUMENT for token 0).
 */
int32_t ce_readiness_signalled(ce_engine *engine, uint64_t token);
/*
 * token will never signal. Returns how many buffers were pending on it, or
 * a negative status: CE_ERR_INVALID_ARGUMENT for token 0, or
 * CE_ERR_EVENT_QUEUE_FULL with nothing changed (poll events and retry).
 */
int32_t ce_readiness_failed(ce_engine *engine, uint64_t token);
/*
 * A token still pending this many ticks (see ce_advance_time) after the
 * buffer was finished counts as failed: CE_READINESS_TIMED_OUT, with the
 * effects of ce_readiness_failed. 0, the default, waits forever.
 */
ce_status ce_set_readiness_timeout(ce_engine *engine, uint64_t ticks);

/*
 * Readiness hooks of a backend that waits for tokens itself (an atomic
 * commit with IN_FENCE_FD, a controller programmed from a completion
 * interrupt). Called with the ctx of ce_engine_init, from within engine
 * calls only. Separate from ce_backend_ops, whose layout is unchanged.
 *
 * Such a backend must never report CE_BACKEND_LATCHED for a commit before
 * every token given for its buffers has signalled or been cleared: the
 * engine takes the latch as proof that the content was complete.
 */
typedef struct ce_readiness_ops {
	/*
	 * Required. buffer's content is complete once token signals; called
	 * before the checks of a ce_present and again before its commit, for
	 * every pending buffer of the frame. The token stays attached until
	 * the next call for the buffer, clear_readiness, readiness_failed, or a
	 * latch of a commit showing it. Return CE_OK, or refuse the token
	 * (never ignore it) with CE_ERR_BACKEND_REJECTED or another code as
	 * for check; ce_present then fails with it and nothing is committed.
	 */
	ce_status (*set_readiness)(void *ctx, uint32_t buffer, uint64_t token);
	/*
	 * Optional. buffer no longer depends on its token: it signalled, or the
	 * buffer is written again or unregistered.
	 */
	void (*clear_readiness)(void *ctx, uint32_t buffer);
	/*
	 * Optional. token will never signal: forget it and never report a
	 * latch for a commit waiting on it. The engine reports such a
	 * submission as dropped once this returns.
	 */
	void (*readiness_failed)(void *ctx, uint64_t token);
} ce_readiness_ops;

/*
 * Registers the readiness hooks (*ops is copied), or removes them if ops is
 * NULL. ops_size must be sizeof(ce_readiness_ops); a different size or a
 * NULL set_readiness is refused with CE_ERR_INVALID_ARGUMENT and changes
 * nothing. Call it right after ce_engine_init, before any buffer is
 * finished with a token.
 */
ce_status ce_set_readiness_ops(ce_engine *engine, const ce_readiness_ops *ops, size_t ops_size);
#define CE_SET_READINESS_OPS(engine, ops) \
	ce_set_readiness_ops((engine), (ops), sizeof(ce_readiness_ops))

/*
 * Release fences, optional: for a backend that can hand the producer one
 * descriptor per released buffer that signals once the display has really
 * stopped reading it (on Linux a sync_file fd, as DrmBackend's
 * take_release_fence gives it). The library never opens, duplicates, waits
 * on or closes a descriptor; it only passes one int32_t from the backend to
 * the caller, at most once per CE_EVENT_RELEASED. Callers and backends that
 * do not use it see no change. Separate from ce_backend_ops, whose layout
 * is unchanged.
 */
typedef struct ce_release_fence_ops {
	/*
	 * Required. Called with the ctx of ce_engine_init, from within
	 * ce_buffer_release_fd only, at most once per CE_EVENT_RELEASED of
	 * buffer. Return CE_OK with the descriptor in *fd_out (>= 0), whose
	 * ownership passes to the caller of ce_buffer_release_fd, or
	 * CE_ERR_NO_RELEASE_FENCE if the backend has none for buffer, or
	 * another negative code as a backend error (passed on unchanged). On
	 * an error the backend keeps ownership of anything it holds.
	 */
	ce_status (*take_release_fd)(void *ctx, uint32_t buffer, int32_t *fd_out);
} ce_release_fence_ops;

/*
 * Registers the release-fence hook (*ops is copied), or removes it if ops is
 * NULL. Returns CE_OK, or CE_ERR_INVALID_ARGUMENT, with nothing changed, if
 * engine is NULL, if ops_size is not sizeof(ce_release_fence_ops) or if
 * take_release_fd is NULL. Released events already delivered stay
 * pending (see ce_buffer_release_fd) across a change of hooks.
 */
ce_status ce_set_release_fence_ops(ce_engine *engine, const ce_release_fence_ops *ops,
				   size_t ops_size);
#define CE_SET_RELEASE_FENCE_OPS(engine, ops) \
	ce_set_release_fence_ops((engine), (ops), sizeof(ce_release_fence_ops))

/*
 * Takes the release fence of buffer. The engine records each
 * CE_EVENT_RELEASED that ce_poll_event delivers for a buffer (with or
 * without hooks registered); one take consumes that record, so a buffer
 * gives at most one descriptor per release.
 *
 * Ownership: on CE_OK, *fd_out holds a descriptor >= 0 that the caller now
 * owns and must close. On any error *fd_out is -1 (when fd_out is not
 * NULL) and no descriptor is transferred.
 *
 * Returns:
 *   CE_OK                    *fd_out holds the descriptor.
 *   CE_ERR_INVALID_ARGUMENT  engine or fd_out is NULL.
 *   CE_ERR_UNKNOWN_BUFFER    buffer is not registered.
 *   CE_ERR_NO_RELEASE_FENCE  no hook is registered, or no CE_EVENT_RELEASED
 *                            was delivered for buffer since its last take
 *                            (a second take after one release), the hook
 *                            not being called; or the hook has no fence.
 *   CE_ERR_BACKEND_PLATFORM  the hook returned CE_OK with a negative
 *                            descriptor, or a positive value.
 *   other negative values    the hook's own error, unchanged.
 * Whenever the hook is called the record is consumed, whatever it returns.
 * Unregistering a buffer drops its record.
 */
ce_status ce_buffer_release_fd(ce_engine *engine, uint32_t buffer, int32_t *fd_out);

/*
 * Advisory planning, stateless: which layers can go on planes, which the
 * caller draws into one composition buffer itself, and why. No engine, no
 * backend, no buffer registration; nothing is committed and nothing is
 * remembered between calls. The same input always gives the same advice.
 *
 * The composed layers are one contiguous run in stacking order: the caller
 * renders them into one buffer of the format in ce_compose_target, which
 * then stands in for the run as one full-output layer. Runs are tried
 * shortest first, lower first, so as few layers as possible are composed.
 */

/* ce_layer_advice.placement */
enum {
	CE_PLACE_PLANE = 0,   /* on a plane: see assignment */
	CE_PLACE_COMPOSE = 1, /* drawn by the caller into the composition buffer */
	CE_PLACE_HIDDEN = 2,  /* entirely off the output */
};

/* ce_layer_advice.blocker: why a layer is not on a plane */
enum {
	CE_BLOCKER_NONE = 0,        /* on a plane, or hidden */
	CE_BLOCKER_STATIC = 1,      /* no plane can take it alone: see reasons */
	CE_BLOCKER_COMBINATION = 2, /* fits a plane alone, not with the others */
	CE_BLOCKER_BACKEND = 3,     /* the check callback refused it */
	CE_BLOCKER_CLIP = 4,        /* cannot be clipped exactly */
	CE_BLOCKER_BUDGET = 5,      /* search budget ended first */
};

/* ce_assignment.layer of the composition target. */
#define CE_COMPOSE_LAYER 0xFFFFFFFFu

/* The buffer the caller renders the composed layers into. */
typedef struct ce_compose_target {
	uint64_t modifier;
	uint32_t format;
	uint8_t blend;   /* CE_BLEND_*: the composed result against what is below */
	uint8_t enabled; /* 0: composition is not allowed */
} ce_compose_target;

/*
 * options must not be NULL; compose is only looked at when compose.enabled is
 * non-zero.
 */
typedef struct ce_advise_options {
	uint32_t max_steps;          /* planner steps per candidate; 0: default */
	uint32_t max_backend_checks; /* check calls in total; 0: default */
	uint32_t max_candidates;     /* candidate runs; 0: default (all) */
	ce_compose_target compose;
} ce_advise_options;

/* The advice for one layer of the frame given to ce_advise. */
typedef struct ce_layer_advice {
	ce_assignment assignment; /* valid if placement == CE_PLACE_PLANE */
	uint32_t reasons;         /* CE_REJECT_*, for CE_BLOCKER_STATIC */
	uint8_t placement;        /* CE_PLACE_* */
	uint8_t blocker;          /* CE_BLOCKER_* */
} ce_layer_advice;

/*
 * The caller must supply a whole ce_advice: ce_advise has no output-length
 * parameter. Written in full on CE_OK, untouched otherwise.
 */
typedef struct ce_advice {
	ce_layer_advice layers[CE_MAX_LAYERS]; /* [0, layer_count), frame order */
	ce_assignment compose;  /* valid if has_compose; layer is CE_COMPOSE_LAYER */
	uint32_t layer_count;
	/*
	 * The composed run, inclusive, as positions in the stacking order of
	 * the layers on the output (bottom first, equal z_order in frame order;
	 * hidden layers have no position). Valid if has_compose.
	 */
	uint32_t compose_low;
	uint32_t compose_high;
	uint8_t has_compose;
} ce_advice;

/*
 * Buffer metadata for ce_advise: the caller's own table. The table may be NULL
 * only with a count of zero; the first entry of an id wins.
 */
typedef struct ce_buffer_entry {
	uint32_t buffer;
	ce_buffer_info info;
} ce_buffer_entry;

/*
 * Returns true if this header and the library agree on the sizes of the
 * ce_advise structures. Call it once at start-up with CE_ABI_CHECK_ADVISE().
 */
bool ce_abi_check_advise(size_t compose_target, size_t advise_options, size_t layer_advice,
			 size_t advice, size_t buffer_entry);
#define CE_ABI_CHECK_ADVISE() \
	ce_abi_check_advise(sizeof(ce_compose_target), sizeof(ce_advise_options), \
			    sizeof(ce_layer_advice), sizeof(ce_advice), sizeof(ce_buffer_entry))

/*
 * Plans frame against caps with the metadata in buffers (the first entry
 * of a buffer id wins; buffers need not be ready).
 *
 * If check is not NULL it is called like ce_backend_ops.check, with ctx,
 * this frame and each legal assignment (e.g. for a DRM TEST_ONLY commit);
 * the composition target's assignment has layer == CE_COMPOSE_LAYER, the
 * other layer indices refer to frame. It returns CE_OK to accept,
 * CE_ERR_BACKEND_REJECTED to try another assignment; any other value stops
 * the call and is reported as by ce_present.
 *
 * Returns CE_OK and writes *advice in full, or a negative status with
 * *advice untouched and *info (if not NULL) filled. With compose.enabled
 * == 0 a frame that does not fit the planes is still CE_OK: every layer on
 * the output is CE_PLACE_COMPOSE with its blocker and has_compose is 0.
 * CE_ERR_NO_COMPOSE_PLANE: not even the composition target alone fits a
 * plane (info->reasons says why, 0 if check refused it).
 * The library converts caps on the stack (about the size of
 * ce_capabilities).
 *
 * Contract (as pinned by crates/composition-ffi/tests/advise_edge_cases.rs):
 *
 * Required pointers: caps, frame, options and advice must not be NULL; a NULL
 * one returns CE_ERR_INVALID_ARGUMENT (info->layer 0) and writes nothing to
 * *advice. info may always be NULL, on success and on failure. When info is
 * given, info->status equals the return value.
 *
 * Buffer table: buffers may be NULL only with buffer_count == 0, which is an
 * empty table; NULL with buffer_count > 0, or a count too large for the address
 * space (more than SIZE_MAX / 2 bytes of entries), is CE_ERR_INVALID_ARGUMENT.
 * With an empty table a layer's buffer is unknown: CE_ERR_UNKNOWN_BUFFER, with
 * info->layer and info->buffer set. Zero layers need no table.
 *
 * Layers: at most CE_MAX_LAYERS (16) layers per call. frame->layer_count above
 * that returns CE_ERR_TOO_MANY_LAYERS; nothing is truncated and no layer is
 * read. This count is checked before frame->layers is tested for NULL, so a
 * count over the limit gives CE_ERR_TOO_MANY_LAYERS even with NULL layers.
 * frame->layers may be NULL only with layer_count == 0; NULL with a
 * non-zero count is CE_ERR_INVALID_ARGUMENT. Exactly 16 layers is accepted and
 * fills advice->layers completely. Zero layers succeeds: layer_count 0,
 * has_compose 0, everything else zero.
 *
 * Output buffer: advice must point to a whole ce_advice (sizeof(ce_advice)
 * bytes, CE_MAX_LAYERS layer entries). There is no output-length parameter and
 * the library cannot detect a smaller buffer; a caller that passes less has
 * undefined behaviour. On CE_OK all of *advice is written: entries from
 * layer_count on are zero. On any other status *advice is not written.
 *
 * Unknown output: frame->output must be the id of one of the first
 * caps->output_count entries of caps->outputs. Otherwise the result is
 * CE_ERR_UNKNOWN_OUTPUT, also with zero layers and also with output_count 0.
 * Counts in caps above the array sizes (CE_MAX_PLANES, CE_MAX_OUTPUTS,
 * CE_MAX_RESOURCE_GROUPS) are clamped to them.
 *
 * Other invalid input: an options->compose.blend that is not a CE_BLEND_*
 * value is CE_ERR_INVALID_ARGUMENT, but only if compose.enabled is non-zero. A
 * layer with an invalid blend or transform is CE_ERR_INVALID_ARGUMENT with
 * info->layer set to its index. An empty source or destination rectangle is
 * CE_ERR_INVALID_SOURCE or CE_ERR_INVALID_DESTINATION with info->layer set.
 * A layer whose buffer id is not in the table is CE_ERR_UNKNOWN_BUFFER.
 * With no plane to take the composition target, CE_ERR_NO_COMPOSE_PLANE.
 *
 * Return codes seen in the tests: CE_OK, CE_ERR_INVALID_ARGUMENT,
 * CE_ERR_UNKNOWN_OUTPUT, CE_ERR_TOO_MANY_LAYERS, CE_ERR_UNKNOWN_BUFFER,
 * CE_ERR_INVALID_SOURCE, CE_ERR_INVALID_DESTINATION, CE_ERR_NO_COMPOSE_PLANE.
 * The other negative statuses come from the planner limits and the check
 * callback; see their definitions.
 *
 * Thread-safety: not specified.
 */
ce_status ce_advise(const ce_capabilities *caps, const ce_buffer_entry *buffers,
		    size_t buffer_count, const ce_frame *frame, const ce_advise_options *options,
		    ce_status (*check)(void *ctx, const ce_frame *frame,
				       const ce_assignment *assignments, size_t count),
		    void *ctx, ce_advice *advice, ce_error_info *info);

/*
 * Per-plane static reasons (CE_REJECT_*) for one layer, without a search:
 * reasons[i] is what stops the layer on caps->planes[i] taken alone;
 * entries past plane_count are 0. A layer entirely off the output gets no
 * reasons. On failure reasons is untouched and *info (if not NULL) says
 * why, with layer 0.
 */
ce_status ce_explain_layer(const ce_capabilities *caps, uint32_t output, const ce_layer *layer,
			   const ce_buffer_info *buffer, uint32_t reasons[CE_MAX_PLANES],
			   ce_error_info *info);

/*
 * Pre-composition (docs/precomposition-design.md): when a frame does not fit
 * the planes, the engine may blend a contiguous run of layers into the
 * buffer of the layer directly beneath them, which then goes on a plane
 * with the result. Two things must be allowed for that:
 *
 * - the destination buffer, at registration: CE_BUFFER_FLAG_ENGINE_WRITABLE
 *   (ce_register_buffer_flags). The producer lets the engine write any pixel
 *   of it between ce_finish_write and its release, and redraws the whole
 *   buffer before presenting it again;
 * - the blended layers, per frame: a compose mask, bit i for layer i
 *   (ce_validate_mask, ce_present_mask). A layer outside the mask gets a
 *   plane or the frame is refused, as with ce_present; ce_layer is
 *   unchanged.
 *
 * The blend is done by the caller's blender (ce_set_blender), synchronously,
 * before the backend commits. Callers that never pass a mask see no change.
 */

/*
 * Status codes of pre-composition:
 *   CE_ERR_ALREADY_BLENDED       the destination was blended and not redrawn
 *                                since, and that blend cannot be reused (see
 *                                ce_present_mask); info->buffer names it.
 *   CE_ERR_NO_BLENDER            a composition and no blender; nothing
 *                                written.
 *   CE_ERR_BLEND_UNKNOWN_BUFFER  the blender cannot access a buffer.
 *   CE_ERR_BLEND_UNSUPPORTED     a format or blend mode it does not
 *                                implement.
 *   CE_ERR_BLEND_PLATFORM        another blender failure; its code is in
 *                                info->platform.
 */
#define CE_ERR_ALREADY_BLENDED (-41)
#define CE_ERR_NO_BLENDER (-60)
#define CE_ERR_BLEND_UNKNOWN_BUFFER (-61)
#define CE_ERR_BLEND_UNSUPPORTED (-62)
#define CE_ERR_BLEND_PLATFORM (-63)

/*
 * Why no run of layers could be pre-composed, with CE_ERR_NO_PLANE
 * (ce_error_info.reasons, beside the CE_REJECT_* above): the buffer beneath
 * the run is not engine-writable (WRITABLE); a layer of the run is not in
 * the mask (MASK); a layer is scaled or transformed (GEOMETRY); a layer of
 * the run reaches beyond the layer beneath (BOUNDS); a format, modifier or
 * blend mode the blender does not implement (FORMAT); the buffer beneath is
 * shown by another layer too (ALIAS).
 */
#define CE_REJECT_COMPOSE_WRITABLE (1u << 11)
#define CE_REJECT_COMPOSE_MASK (1u << 12)
#define CE_REJECT_COMPOSE_GEOMETRY (1u << 13)
#define CE_REJECT_COMPOSE_BOUNDS (1u << 14)
#define CE_REJECT_COMPOSE_FORMAT (1u << 15)
#define CE_REJECT_COMPOSE_ALIAS (1u << 16)

/* Flags of ce_register_buffer_flags. */
#define CE_BUFFER_FLAG_ENGINE_WRITABLE (1u << 0)

/* A compose mask with every layer a frame can have (bits 0 to CE_MAX_LAYERS - 1). */
#define CE_COMPOSE_MASK_ALL 0xFFFF

/* Blended layers of one composition: all but its destination (CE_MAX_LAYERS - 1). */
#define CE_MAX_BLEND_SOURCES 15

/* One blended layer of a composition. */
typedef struct ce_blend_source {
	uint32_t layer;      /* index into ce_frame.layers */
	ce_rect source;      /* in the layer's buffer pixels, clipped */
	ce_rect destination; /* in the destination layer's buffer pixels; same size */
} ce_blend_source;

/*
 * The composition of a plan. Written in full on CE_OK by ce_*_mask (one) and
 * ce_*_multi (an array); with has_composition 0 every other field is 0.
 */
typedef struct ce_composition {
	ce_blend_source sources[CE_MAX_BLEND_SOURCES]; /* [0, source_count), bottom first */
	uint32_t destination_layer; /* the layer whose buffer is written; it is on a plane */
	uint32_t source_count;
	uint32_t blended;           /* bit i set if layer i is blended */
	uint8_t has_composition;
} ce_composition;

/* One source blended over the destination; rectangles are clipped and equal in size. */
typedef struct ce_blend_op {
	uint32_t src;      /* buffer read: the blended layer's */
	ce_rect src_rect;  /* in src's pixels */
	ce_rect dst_rect;  /* in the destination buffer's pixels */
	uint16_t alpha;    /* the layer's alpha; CE_ALPHA_OPAQUE for none */
	uint8_t blend;     /* CE_BLEND_* */
} ce_blend_op;

/*
 * The blender, implemented by the platform, which alone can map buffers and
 * maintain caches. Separate from ce_backend_ops, whose layout is unchanged.
 */
typedef struct ce_blender {
	void *user; /* passed to blend as is; may be NULL */
	/*
	 * Required. Blend ops[0] to ops[op_count - 1], in order, over buffer
	 * dst, and return the number of pixels written (0 to UINT32_MAX), or
	 * a negative code: CE_ERR_BLEND_UNKNOWN_BUFFER (reported with
	 * ce_error_info.buffer = dst), CE_ERR_BLEND_UNSUPPORTED, or any other
	 * negative value, reported as CE_ERR_BLEND_PLATFORM with that value in
	 * ce_error_info.platform (INT32_MIN if below it). A value above
	 * UINT32_MAX is reported as CE_ERR_BLEND_PLATFORM with platform 0.
	 * Called from within ce_present_mask and ce_present_multi only, once
	 * per composition, bottom first, with 1 to CE_MAX_BLEND_SOURCES ops
	 * valid for the call; the sources are no longer read once it returns.
	 * ce_fill_buffer also calls it, once, with one CE_BLEND_OPAQUE op.
	 * It must not call the engine.
	 */
	int64_t (*blend)(void *user, uint32_t dst, const ce_blend_op *ops, size_t op_count);
} ce_blender;

/*
 * Returns true if this header and the library agree on the sizes of the
 * pre-composition structures. Call it once at start-up with
 * CE_ABI_CHECK_PRECOMPOSE().
 */
bool ce_abi_check_precompose(size_t blend_source, size_t composition, size_t blend_op,
			     size_t blender);
#define CE_ABI_CHECK_PRECOMPOSE() \
	ce_abi_check_precompose(sizeof(ce_blend_source), sizeof(ce_composition), \
				sizeof(ce_blend_op), sizeof(ce_blender))

/*
 * Registers a buffer with flags (CE_BUFFER_FLAG_*); as ce_register_buffer
 * otherwise, which is this with flags 0. An unknown flag is refused with
 * CE_ERR_INVALID_ARGUMENT and nothing is registered.
 */
ce_status ce_register_buffer_flags(ce_engine *engine, uint32_t buffer, const ce_buffer_info *info,
				   uint32_t flags);

/*
 * Plans frame without submitting it, allowing the layers in compose_mask to
 * be pre-composed if the frame does not fit the planes as it is; with a
 * mask of 0 it plans as ce_present does. On CE_OK *composition (if not
 * NULL) is written in full. On failure it is untouched and *info (if not
 * NULL) says why. Nothing on the display changes. With
 * ce_set_max_compositions above 1 the plan may have more than one
 * composition: this reports the first (bottom) one, ce_validate_multi all.
 *
 * Arguments are checked as by ce_present: engine and frame must not be
 * NULL, layer_count above CE_MAX_LAYERS is CE_ERR_TOO_MANY_LAYERS, NULL
 * layers with a non-zero count and an invalid blend or transform are
 * CE_ERR_INVALID_ARGUMENT. A compose_mask bit outside CE_COMPOSE_MASK_ALL is
 * CE_ERR_INVALID_ARGUMENT; bits of layers the frame does not have are
 * ignored.
 */
ce_status ce_validate_mask(ce_engine *engine, const ce_frame *frame, uint32_t compose_mask,
			   ce_composition *composition, ce_error_info *info);

/*
 * ce_present with compose_mask, planned as by ce_validate_mask. A plan with
 * a composition is blended by the blender of ce_set_blender before the
 * backend commits; without a blender it fails with CE_ERR_NO_BLENDER and
 * nothing is written. The blended layers' buffers get CE_EVENT_RELEASED
 * when the blend returns; no event says a blended layer was presented: it
 * is on screen when the submission showing the destination is.
 *
 * The destination counts as blended from the blend until its producer
 * redraws it (ce_begin_write), even if the blend or the backend commit
 * failed. Meanwhile another frame blending into it is refused with
 * CE_ERR_ALREADY_BLENDED (info->buffer names it). The same frame again (a
 * retry after a failed commit) is not blended twice; it is refused with
 * CE_ERR_ALREADY_BLENDED too if the blend had failed or a blended layer's
 * buffer was redrawn since.
 *
 * A pending frame gives CE_ERR_BUSY as by ce_present. A destination or a
 * blended layer's buffer that is being drawn or waits for a readiness token
 * is refused with CE_ERR_BUFFER_NOT_READY, also when the same frame is
 * retried and the layer would not be read again. A destination that is
 * submitted or on screen and was not blended since its producer drew it is
 * refused with CE_ERR_BUFFER_IN_USE, unless CE_ERR_BUSY applies.
 * info->buffer names the buffer.
 *
 * While a frame is pending and cannot be replaced, a buffer the frame shows
 * (the destination is one) that is being drawn still gives
 * CE_ERR_BUFFER_NOT_READY, but a buffer that is only a blended layer and is
 * being drawn gives CE_ERR_BUSY first. A pending readiness token likewise
 * gives CE_ERR_BUSY first on a blended layer, and on the destination if the
 * backend waits for tokens (ce_set_readiness_ops).
 *
 * On CE_OK *submission and *composition (each if not NULL) are written; on
 * failure neither is and *info (if not NULL) says why. With
 * ce_set_max_compositions above 1 it may blend more compositions than the
 * first (bottom) one it reports; ce_present_multi reports all of them.
 */
ce_status ce_present_mask(ce_engine *engine, const ce_frame *frame, uint32_t compose_mask,
			  uint64_t *submission, ce_composition *composition, ce_error_info *info);

/*
 * Registers the blender (*blender is copied), or removes it if blender is
 * NULL. Returns CE_OK, or CE_ERR_INVALID_ARGUMENT, with nothing changed, if
 * engine is NULL, if blender_size is not sizeof(ce_blender) or if blend is
 * NULL.
 */
ce_status ce_set_blender(ce_engine *engine, const ce_blender *blender, size_t blender_size);
#define CE_SET_BLENDER(engine, blender) \
	ce_set_blender((engine), (blender), sizeof(ce_blender))

/*
 * Fills spare with the whole of background through *blender, so that spare
 * can be the destination of a composition while the producer of the usual
 * destination has stopped (docs/precomposition-q10-stopped-producer.md,
 * §5). The blender decides the alpha bytes: with ce_blend the colour
 * channels are copied exactly and every alpha byte of spare becomes 0xFF, so
 * a translucent CE_FORMAT_ARGB8888 background comes out opaque. spare must be
 * registered CE_BUFFER_FLAG_ENGINE_WRITABLE; background is a buffer of the
 * same size the client owns (a copy of the destination taken before its first
 * blend, or a solid colour). Two spares, used in turn: the one on screen
 * cannot be filled. blender is this call's table, not the one of
 * ce_set_blender (which may be the same); its blend is called once, with
 * dst = spare and one op: src = background, src_rect = dst_rect = the whole
 * buffer, CE_ALPHA_OPAQUE, CE_BLEND_OPAQUE.
 *
 * Refused with nothing changed (spare keeps its state, blend is not
 * called), checked in this order:
 *   CE_ERR_INVALID_ARGUMENT     engine or pixels is NULL, or blender->blend
 *                               is NULL.
 *   CE_ERR_UNKNOWN_BUFFER       spare or background is not registered
 *                               (info->buffer names it).
 *   CE_ERR_DUPLICATE_BUFFER     spare equals background.
 *   CE_ERR_BUFFER_NOT_WRITABLE  spare is not engine-writable.
 *   CE_ERR_BUFFER_IN_USE        spare is submitted or on screen.
 *   CE_ERR_BUFFER_NOT_READY     spare or background is being drawn or
 *                               waits for a readiness token (info->buffer
 *                               names it).
 *   CE_ERR_BLEND_UNSUPPORTED    the two buffers differ in size.
 *   CE_ERR_NO_BLENDER           blender is NULL.
 *
 * Otherwise blend runs. On CE_OK *pixels is the count it returned and spare
 * is a fresh frame: ready, not blended, a valid destination of the next
 * composition (with the layer showing it in the frame in place of the
 * stopped destination). If blend fails, its error is returned as by
 * ce_present_mask (CE_ERR_BLEND_UNKNOWN_BUFFER with info->buffer = spare,
 * CE_ERR_BLEND_UNSUPPORTED, CE_ERR_BLEND_PLATFORM with info->platform) and
 * spare is spoiled: a composition into it is refused with
 * CE_ERR_ALREADY_BLENDED until it is filled again or redrawn
 * (ce_begin_write). *pixels is written on CE_OK only; *info (if not NULL)
 * always, with status equal to the return value. The fill emits no event.
 */
ce_status ce_fill_buffer(ce_engine *engine, uint32_t spare, uint32_t background,
			 const ce_blender *blender, uint32_t *pixels, ce_error_info *info);

/*
 * Several pre-compositions per frame (docs/precomposition-q10-multi.md),
 * opt-in. By default a frame has at most one composition, as above. With
 * ce_set_max_compositions(engine, 2) a frame that no single composition
 * places may be planned with two disjoint ones, each blending a run of
 * layers into the buffer of the layer directly beneath it (never under a
 * layer of the run); a frame one composition places is planned as with 1.
 * The blender is called once per composition, bottom first. Each
 * destination follows the rules of ce_present_mask; a failed blend stops at
 * its composition: the destinations blended before it, and its own, count as
 * blended, the ones after it are untouched. ce_composition, ce_blend_op and
 * ce_blender are unchanged, and so is CE_ABI_CHECK_PRECOMPOSE().
 */

/* Most compositions one frame may have; the largest value ce_set_max_compositions takes. */
#define CE_MAX_COMPOSITIONS 2

/*
 * With more than one composition allowed, in ce_error_info.reasons beside
 * CE_REJECT_COMPOSE_*: a run failed only because the buffer beneath it is
 * not engine-writable while a layer of the run is; blending under a layer
 * of the run is refused.
 */
#define CE_REJECT_COMPOSE_BELOW (1u << 17)

/*
 * Sets how many compositions one frame may have: 1 (the default) to
 * CE_MAX_COMPOSITIONS. Returns CE_OK, or CE_ERR_INVALID_ARGUMENT, with
 * nothing changed, if engine is NULL or n is out of range.
 */
ce_status ce_set_max_compositions(ce_engine *engine, uint32_t n);

/*
 * ce_validate_mask reporting every composition: on CE_OK out[0] to
 * out[*written - 1] hold them, bottom first, and the rest of out[0] to
 * out[out_count - 1] is zeroed (has_composition 0). out must not be NULL and
 * out_count must be at least the value of ce_set_max_compositions (1 by
 * default; CE_MAX_COMPOSITIONS always suffices), otherwise the call returns
 * CE_ERR_INVALID_ARGUMENT before planning. On failure neither out nor
 * *written is written, and *info (if not NULL) says why. written may be
 * NULL.
 */
ce_status ce_validate_multi(ce_engine *engine, const ce_frame *frame, uint32_t compose_mask,
			    ce_composition *out, size_t out_count, uint32_t *written,
			    ce_error_info *info);

/*
 * ce_present_mask reporting every composition, as ce_validate_multi does.
 * On CE_OK *submission (if not NULL), out and *written (if not NULL) are
 * written; on failure none of them is and *info (if not NULL) says why.
 * out_count is checked as by ce_validate_multi, before anything is planned,
 * blended or committed. A pending frame, and a destination or a blended
 * layer's buffer that is not ready, give the codes of ce_present_mask
 * (CE_ERR_BUSY, CE_ERR_BUFFER_NOT_READY or CE_ERR_BUFFER_IN_USE), with the
 * same precedence between them.
 */
ce_status ce_present_multi(ce_engine *engine, const ce_frame *frame, uint32_t compose_mask,
			   uint64_t *submission, ce_composition *out, size_t out_count,
			   uint32_t *written, ce_error_info *info);

/*
 * The reference blender (composition-blend, docs/precomposition-design.md
 * §4.2) for C callers: to time it, or to use it inside a ce_blender. It
 * knows nothing of the engine. Pixels are 32-bit words A << 24 | R << 16 |
 * G << 8 | B (DRM ARGB8888/XRGB8888 on a little-endian machine).
 */

/* ce_blend: a surface's stride is below its width, its memory holds fewer
 * than (height - 1) * stride + width words, or the sizes overflow. */
#define CE_ERR_BLEND_BAD_SURFACE (-64)
/* ce_blend: map_word_count is below ce_blend_map_words of the source. */
#define CE_ERR_BLEND_BAD_MAP (-65)

/*
 * A surface of ce_blend. width, height and stride are in pixels; len is the
 * number of words of memory at pixels, which ce_blend never reads or writes
 * beyond. pixels may be NULL only with len 0. The source is only read.
 */
typedef struct ce_blend_surface {
	uint32_t *pixels; /* aligned to 4 bytes */
	size_t len;       /* words at pixels; at least (height - 1) * stride + width */
	uint32_t width;
	uint32_t height;
	uint32_t stride;  /* >= width */
} ce_blend_surface;

/*
 * What ce_blend does: the source rectangle (src_x, src_y, src_width,
 * src_height) of the source is blended with its top-left corner at (dst_x,
 * dst_y) of the destination, as ce_blend_op describes a blend.
 */
typedef struct ce_blend_params {
	uint32_t dst_format; /* CE_FORMAT_XRGB8888 or CE_FORMAT_ARGB8888 */
	uint32_t src_x;
	uint32_t src_y;
	uint32_t src_width;
	uint32_t src_height;
	uint32_t dst_x;
	uint32_t dst_y;
	uint16_t alpha;      /* plane alpha; CE_ALPHA_OPAQUE for none */
	uint8_t blend;       /* CE_BLEND_*: how the source pixels are read */
} ce_blend_params;

/*
 * Returns true if this header and the library agree on the sizes of the
 * ce_blend structures. Call it once at start-up with CE_ABI_CHECK_BLEND().
 */
bool ce_abi_check_blend(size_t surface, size_t params);
#define CE_ABI_CHECK_BLEND() \
	ce_abi_check_blend(sizeof(ce_blend_surface), sizeof(ce_blend_params))

/*
 * Words of the coverage map of a width x height source (one bit per run of
 * 16 pixels, each row starting on a word), or SIZE_MAX if that does not fit
 * a size_t.
 */
size_t ce_blend_map_words(uint32_t width, uint32_t height);

/*
 * Blends the source rectangle of *src over *dst as *params says, and
 * returns the number of destination pixels written (0 to UINT32_MAX) or a
 * negative ce_status, so that a ce_blender can return it as is. Parts
 * outside either surface are clipped away; a rectangle entirely outside
 * writes 0 pixels. The result is within 1 LSB of the exact blend. At plane
 * alpha CE_ALPHA_OPAQUE an opaque source pixel (any pixel with
 * CE_BLEND_OPAQUE, else one with alpha 0xFF) has its colour channels copied
 * exactly, and 0xFF is written to the destination's alpha byte in either
 * dst_format, whatever the source's alpha byte holds. In every mode but
 * CE_BLEND_OPAQUE a source pixel with alpha 0 leaves its destination pixel as
 * it was, alpha byte included, even where the return value counts it. Every
 * other source pixel inside the clipped rectangle leaves 0xFF in the alpha
 * byte of a CE_FORMAT_XRGB8888 destination.
 *
 * With map_words not NULL the coverage map of the source is rebuilt there
 * first (map_word_count must be at least ce_blend_map_words(src->width,
 * src->height)) and only its runs with a non-zero alpha are visited; the
 * pixels written are the same as without a map. The map is neither built
 * nor read for CE_BLEND_OPAQUE. map_words NULL with map_word_count 0 blends
 * without a map. The map words are scratch: their content after the call,
 * even a refused one, is unspecified.
 *
 * Refused calls leave the destination pixels as they were:
 *   CE_ERR_INVALID_ARGUMENT    dst, src or params is NULL; a pointer is NULL
 *                              with a non-zero length or not aligned to 4
 *                              bytes; a length is above PTRDIFF_MAX
 *                              bytes or runs past the end of the address
 *                              space; the memory of dst, src and the map
 *                              (when it is used) overlaps.
 *   CE_ERR_BLEND_UNSUPPORTED   dst_format or blend has another value.
 *   CE_ERR_BLEND_BAD_SURFACE   a surface's len, stride or sizes, as above.
 *   CE_ERR_BLEND_BAD_MAP       map_word_count is too small.
 *
 * The caller guarantees that dst->pixels is valid for reads and writes of
 * dst->len words, src->pixels for reads of src->len words and map_words for
 * reads and writes of map_word_count words, and that no other thread
 * accesses that memory during the call. No allocation; it does not block.
 */
int64_t ce_blend(const ce_blend_surface *dst, const ce_blend_surface *src,
		 const ce_blend_params *params, uint32_t *map_words, size_t map_word_count);

/*
 * A byte range of a destination surface: length bytes from byte offset,
 * counted from the start of the surface (dst->pixels).
 */
typedef struct ce_blend_range {
	size_t offset;
	size_t length;
} ce_blend_range;

/*
 * Returns true if this header and the library agree on the size of
 * ce_blend_range. Call it once at start-up with CE_ABI_CHECK_BLEND_RANGE(),
 * next to CE_ABI_CHECK_BLEND().
 */
bool ce_abi_check_blend_range(size_t range);
#define CE_ABI_CHECK_BLEND_RANGE() ce_abi_check_blend_range(sizeof(ce_blend_range))

/*
 * Reports which bytes of the destination ce_blend with the same dst, src,
 * params and map writes, so that a platform whose display master is not
 * coherent with the CPU cache cleans only those (docs/precomposition-design.md
 * §6.2). Returns the number of entries of ranges used (0 if everything is
 * clipped away or nothing is covered) or a negative ce_status. Pixel memory
 * is neither read nor written.
 *
 * The ranges are byte offsets from the start of the destination surface, in
 * ascending order: one per written span of a row, adjacent ones merged. If
 * range_capacity is too small, the last entry is widened to cover all that
 * remains, so the ranges always cover every written byte but may then cover
 * others too. The caller rounds them to cache lines (offset down, end up).
 * Entries beyond the returned number are left as they were.
 *
 * To use a map, call this after ce_blend: map_words is the map which a
 * ce_blend of the same source, not CE_BLEND_OPAQUE, left there when it
 * returned 0 or more. For this use its content after such a call is
 * specified, as long as neither the words nor the source change. It is only
 * read here, and not at all for CE_BLEND_OPAQUE. map_words NULL with
 * map_word_count 0 gives the ranges of a blend without a map: they also
 * cover a blend with one, and can be asked for before it.
 *
 * Refused calls write nothing. What ce_blend refuses is refused with the
 * same code, and besides:
 *   CE_ERR_INVALID_ARGUMENT    ranges is NULL with a non-zero capacity, not
 *                              aligned for ce_blend_range, longer than
 *                              PTRDIFF_MAX bytes or past the end of the
 *                              address space; its memory overlaps that of
 *                              dst, src or the map (when it is used);
 *                              range_capacity is 0 and the clipped
 *                              rectangle is not empty.
 *
 * The caller guarantees that map_words is valid for reads of map_word_count
 * words and ranges for writes of range_capacity entries, and that no other
 * thread writes the map or accesses ranges during the call. No allocation;
 * it does not block.
 */
int64_t ce_blend_touched_ranges(const ce_blend_surface *dst, const ce_blend_surface *src,
				const ce_blend_params *params, const uint32_t *map_words,
				size_t map_word_count, ce_blend_range *ranges,
				size_t range_capacity);

/*
 * Copies the source rectangle of *src to *dst as *params says, without ever
 * reading a destination pixel, and returns the number of destination pixels
 * written (0 to UINT32_MAX) or a negative ce_status. It takes the structures
 * of ce_blend (CE_ABI_CHECK_BLEND() covers them) and clips as it does.
 *
 * A caller may use it instead of ce_blend when the source only overwrites:
 * params->blend is CE_BLEND_OPAQUE and params->alpha is CE_ALPHA_OPAQUE. The
 * return value and the destination pixels are then the same as ce_blend's,
 * in either dst_format: the source's colour channels, and 0xFF in the alpha
 * byte whatever the source's alpha byte holds. A source in another mode
 * qualifies only if the caller knows that every pixel of the rectangle has
 * alpha 0xFF, and then passes CE_BLEND_OPAQUE. There is no coverage map:
 * every pixel of the clipped rectangle is written. ce_blend_touched_ranges
 * with the same dst, src and params gives the bytes written.
 *
 * It never falls back to a blend. Refused calls leave the destination pixels
 * as they were:
 *   CE_ERR_INVALID_ARGUMENT    as for ce_blend without a map: a NULL, a
 *                              misaligned pointer, a length too large, or
 *                              memory of dst and src that overlaps.
 *   CE_ERR_BLEND_UNSUPPORTED   dst_format is not one of ce_blend's, blend is
 *                              not CE_BLEND_OPAQUE, or alpha is not
 *                              CE_ALPHA_OPAQUE.
 *   CE_ERR_BLEND_BAD_SURFACE   a surface's len, stride or sizes, as for
 *                              ce_blend.
 *
 * The caller guarantees that dst->pixels is valid for reads and writes of
 * dst->len words and src->pixels for reads of src->len words, and that no
 * other thread accesses that memory during the call. No allocation; it does
 * not block.
 */
int64_t ce_blend_copy_opaque(const ce_blend_surface *dst, const ce_blend_surface *src,
			     const ce_blend_params *params);

#ifdef __cplusplus
}
#endif

#endif /* COMPOSITION_ENGINE_H_ */
