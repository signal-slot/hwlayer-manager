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
/* ce_present_blending: neither the planes nor a blend fit the frame. */
#define CE_ERR_NO_COMPOSITION (-20)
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
#define CE_ERR_ALREADY_BLENDED (-41) /* the buffer holds blended layers this frame does not have */
/* The backend failed. */
#define CE_ERR_BACKEND_BUSY (-50)
#define CE_ERR_DEVICE_LOST (-51)
#define CE_ERR_BACKEND_PLATFORM (-52)
#define CE_ERR_BACKEND_UNKNOWN_BUFFER (-53)
#define CE_ERR_BLEND (-54) /* the blend hook failed */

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
	 * The device is gone. Reported last: when a frame was pending, the
	 * events before it, in this order, are CE_EVENT_DROPPED for the
	 * pending submission, CE_EVENT_RELEASED for its buffers, and
	 * CE_EVENT_RELEASED for the buffer that was on screen, if any. No
	 * CE_EVENT_PRESENTED is reported. Every buffer ends in
	 * CE_BUFFER_READY. With nothing pending, only this event is reported.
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
	uint32_t reasons; /* CE_REJECT_* for CE_ERR_NO_PLANE, CE_COMPOSE_BLOCKER_* for CE_ERR_NO_COMPOSITION */
	uint32_t buffer;  /* buffer id, for buffer-related errors */
	int32_t platform; /* backend code, for CE_ERR_BACKEND_PLATFORM and CE_ERR_BLEND */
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
 * failure nothing changed and *info (if not NULL) says why.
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
 * Blending, optional: for frames with more layers than planes. The engine
 * can have the backend blend layers into the buffer of the layer beneath
 * them, in place, and show the result on one plane. This is software
 * composition by the backend, not by the display hardware. It happens only
 * if the backend registered ce_blend_ops, the client named the layers in
 * ce_present_blending, and the buffer written was registered with
 * ce_register_engine_writable. Separate from ce_backend_ops, whose layout
 * is unchanged.
 */
typedef struct ce_blend_op {
	uint32_t source;     /* buffer to read */
	ce_rect source_rect; /* in pixels of the source buffer */
	ce_rect target_rect; /* in pixels of the target buffer; same size */
	uint16_t alpha;      /* plane alpha, CE_ALPHA_OPAQUE for none */
	uint8_t blend;       /* CE_BLEND_* */
} ce_blend_op;

/* Both are required. Called with the ctx of ce_engine_init, from within
 * ce_present_blending only; op is valid during the call. */
typedef struct ce_blend_ops {
	/*
	 * Can the backend do this blend: formats, layouts, mappings? The
	 * engine has checked the rectangles. Must not write.
	 */
	bool (*can_blend)(void *ctx, uint32_t target, const ce_blend_op *op);
	/*
	 * Blends op into target. The target is neither on screen nor waiting
	 * to be. On return the pixels must be visible to the display (cache
	 * maintenance is the backend's) and the source is no longer read.
	 * Return CE_OK with the number of pixels written in *pixels, or a
	 * negative status, which ce_present_blending reports as CE_ERR_BLEND
	 * with the status in info->platform; the target's content then counts
	 * as lost until it is written again.
	 */
	ce_status (*blend)(void *ctx, uint32_t target, const ce_blend_op *op, uint32_t *pixels);
} ce_blend_ops;

/*
 * Registers the blend hooks (*ops is copied), or removes them if ops is
 * NULL. Returns CE_OK, or CE_ERR_INVALID_ARGUMENT, with nothing changed, if
 * engine is NULL, if ops_size is not sizeof(ce_blend_ops) or if a function
 * is NULL.
 */
ce_status ce_set_blend_ops(ce_engine *engine, const ce_blend_ops *ops, size_t ops_size);
#define CE_SET_BLEND_OPS(engine, ops) \
	ce_set_blend_ops((engine), (ops), sizeof(ce_blend_ops))

/*
 * Like ce_register_buffer, and allows the engine to have layers blended into
 * the buffer once it is finished. The producer promises to draw the whole
 * buffer again, or at least every pixel that was blended, each time before
 * ce_finish_write: a blend is never undone.
 */
ce_status ce_register_engine_writable(ce_engine *engine, uint32_t buffer,
				      const ce_buffer_info *info);

/* What ce_present_blending blended. */
typedef struct ce_composition {
	uint32_t target; /* index of the layer written into, if layers is not 0 */
	uint32_t layers; /* bit i: layer i was blended; 0: planes sufficed */
} ce_composition;

/* Why a layer could not be blended (info->reasons of CE_ERR_NO_COMPOSITION);
 * info->layer is the layer in the way. */
enum {
	CE_COMPOSE_BLOCKER_NOT_ALLOWED = 1,         /* not in blendable */
	CE_COMPOSE_BLOCKER_TARGET_NOT_WRITABLE = 2, /* not from ce_register_engine_writable */
	CE_COMPOSE_BLOCKER_TARGET_NOT_OPAQUE = 3,   /* the layer beneath is translucent */
	CE_COMPOSE_BLOCKER_SCALED = 4,
	CE_COMPOSE_BLOCKER_TRANSFORMED = 5,
	CE_COMPOSE_BLOCKER_OUTSIDE_TARGET = 6,      /* reaches beyond the layer beneath */
	CE_COMPOSE_BLOCKER_TARGET_SHARED = 7,       /* another layer shows the target's buffer */
	CE_COMPOSE_BLOCKER_BACKEND = 8,             /* can_blend refused, or no hooks */
};

/*
 * ce_present that may blend the layers named in blendable (bit i: layer i of
 * the frame) into the layer beneath them. Planes alone are tried first; then
 * as few layers as possible are blended, lower ones first. *composition (if
 * not NULL) is written on success only.
 *
 * A blended layer's buffer is released (CE_EVENT_RELEASED) once the frame is
 * accepted, not when it is latched. All buffers of a blend must be complete,
 * also with a backend that waits for readiness tokens, and the target must
 * not be in use (CE_ERR_BUFFER_NOT_READY, CE_ERR_BUFFER_IN_USE).
 *
 * If the backend's commit fails after the blend, the same frame can be
 * presented again and is not blended twice. Any other use of a blended
 * buffer is CE_ERR_ALREADY_BLENDED until its producer has written it again.
 */
ce_status ce_present_blending(ce_engine *engine, const ce_frame *frame, uint32_t blendable,
			      ce_composition *composition, uint64_t *submission,
			      ce_error_info *info);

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

#ifdef __cplusplus
}
#endif

#endif /* COMPOSITION_ENGINE_H_ */
