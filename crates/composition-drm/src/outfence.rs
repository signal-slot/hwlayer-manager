//! Completion fences through the CRTC property `OUT_FENCE_PTR`
//! (`docs/sync-fences.md` §3.2, design (d) of
//! `docs/fences/out-fence-request.md`).
//!
//! The rules:
//!
//! - **Where listed.** A real commit (`Purpose::Commit`) for an output whose
//!   CRTC lists `OUT_FENCE_PTR` ([`DrmBackend::output_out_fence_supported`])
//!   carries exactly one `OUT_FENCE_PTR` entry, on that CRTC. A CRTC without
//!   the property gets none, and its request is the same as before.
//! - **Never on `TEST_ONLY`.** A successful check would install a
//!   descriptor as well (`drm_atomic_uapi.c`, read from source in the note),
//!   so `check` never carries the property.
//! - **Required but missing.** The out-fence is not opt-in: it is requested
//!   wherever the CRTC lists the property, with or without a call to
//!   [`DrmBackend::require_out_fence`]. That call only adds a refusal: a
//!   frame for that output on a CRTC without `OUT_FENCE_PTR` is refused with
//!   [`BackendError::Rejected`] by `check` and `commit`, before the kernel is
//!   asked; the fence is never silently missing. Without the call such a
//!   frame goes through with no out-fence.
//! - **Ownership.** The value is the address of a boxed
//!   [`composition_fd::OutFenceSlot`], alive across the ioctl. After a
//!   successful commit the descriptor the kernel installed is taken into an
//!   [`OwnedFd`] at once and kept per output until the next successful
//!   commit on that output replaces and closes it, until the caller takes it
//!   with [`DrmBackend::take_out_fence`], or until the backend is dropped.
//!   The latch (the page-flip event) does not close it: an output's first
//!   commit is a blocking modeset whose page-flip event is already readable
//!   when the ioctl returns, so a fence closed at the latch could be gone
//!   before the caller had a chance to take it. A signalled `sync_file`
//!   stays valid to poll. After a failed commit the kernel installs nothing,
//!   the slot is discarded and the fence kept before stays. So at most one
//!   descriptor per output is open at any time; none leaks per commit.
//! - **Errors.** No new [`BackendError`] variant. A refused commit goes
//!   through the backend's usual mapping.
//!
//! The page-flip event stays the latch; the out-fence signals at the same
//! point and is for exporting to a producer (§3.2). That export is
//! [`crate::releasefence`]: each successful commit's out-fence is duplicated
//! once and becomes the release fence of every buffer the commit takes off
//! screen ([`DrmBackend::take_release_fence`]); what is kept here is not
//! affected by it.
//!
//! The one `unsafe` call (adopting the kernel's descriptor number) is in
//! `composition-fd`; this crate stays `#![forbid(unsafe_code)]`. Host tests
//! on recorded topologies only (`tests/fence_out_request.rs`); not run on
//! hardware.

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use composition_core::{BackendError, Frame, OutputId};
use composition_fd::OutFenceSlot;
use drm::control::atomic::AtomicModeReq;
use drm::control::{property, RawResourceHandle};

use crate::fence::{FenceProperty, FenceTable, Purpose};
use crate::DrmBackend;

/// The `OUT_FENCE_PTR` entry of one real commit, with the cell the kernel
/// writes the descriptor number to. Keep it until the ioctl has returned,
/// then hand it to [`OutFences::committed`] or [`OutFences::failed`].
#[derive(Debug)]
pub struct OutFenceRequest {
    output: OutputId,
    property: u32,
    slot: Box<OutFenceSlot>,
}

impl OutFenceRequest {
    /// The output (CRTC) the request is for.
    pub fn output(&self) -> OutputId {
        self.output
    }

    /// The property value: CRTC object, `OUT_FENCE_PTR` id, and the
    /// address of the cell (never zero).
    pub fn property(&self) -> FenceProperty {
        FenceProperty {
            object: self.output.0,
            property: self.property,
            value: self.slot.as_ptr_value(),
        }
    }

    /// Adds the property to `request`.
    pub fn apply(&self, request: &mut AtomicModeReq) {
        let p = self.property();
        let (Some(object), Some(prop)) = (
            RawResourceHandle::new(p.object),
            drm::control::from_u32::<property::Handle>(p.property),
        ) else {
            return;
        };
        request.add_raw_property(object, prop, p.value);
    }
}

/// Which outputs need an out-fence, and the out-fence of the last commit on
/// each output, if not taken. Kept by [`DrmBackend`]; public so that the request building
/// can be tested on recorded topologies without a device.
#[derive(Debug, Default)]
pub struct OutFences {
    required: Vec<OutputId>,
    held: Vec<(OutputId, OwnedFd)>,
}

impl OutFences {
    /// Nothing required, nothing held.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether frames for `output` must carry an out-fence.
    pub fn set_required(&mut self, output: OutputId, required: bool) {
        self.required.retain(|o| *o != output);
        if required {
            self.required.push(output);
        }
    }

    /// Whether frames for `output` must carry an out-fence.
    pub fn is_required(&self, output: OutputId) -> bool {
        self.required.contains(&output)
    }

    /// The `OUT_FENCE_PTR` entry for a frame on `output`.
    ///
    /// `None` for [`Purpose::Check`] and for a CRTC without the property.
    /// [`BackendError::Rejected`] if the output requires an out-fence and its
    /// CRTC does not list the property, for either purpose.
    pub fn request(
        &self,
        table: &FenceTable,
        output: OutputId,
        purpose: Purpose,
    ) -> Result<Option<OutFenceRequest>, BackendError> {
        let Some(property) = table.output_out_fence(output) else {
            if self.is_required(output) {
                return Err(BackendError::Rejected);
            }
            return Ok(None);
        };
        Ok(match purpose {
            Purpose::Check => None,
            Purpose::Commit => Some(OutFenceRequest {
                output,
                property,
                slot: Box::new(OutFenceSlot::new()),
            }),
        })
    }

    /// After a successful commit: takes the descriptor the kernel wrote and
    /// keeps it for the output, closing one kept before.
    pub fn committed(&mut self, request: Option<OutFenceRequest>) {
        let Some(request) = request else {
            return;
        };
        let output = request.output;
        let taken = request.slot.take_after_ok_commit();
        self.held.retain(|(o, _)| *o != output);
        if let Some(fd) = taken {
            self.held.push((output, fd));
        }
    }

    /// After a failed commit: the kernel installed nothing.
    pub fn failed(&mut self, request: Option<OutFenceRequest>) {
        if let Some(request) = request {
            request.slot.discard_after_failed_commit();
        }
    }

    /// The commit on `output` latched. Does nothing: the out-fence has
    /// signalled but stays kept, and takeable, until the next successful
    /// commit on the output replaces it. (It used to be closed here, which
    /// lost the fence of a blocking modeset commit: that commit's page-flip
    /// event is dispatched before the caller can take anything.) Kept so
    /// that existing callers still compile; the backend no longer calls it.
    pub fn latched(&mut self, _output: OutputId) {}

    /// The out-fence of the last commit on `output`, if not taken.
    pub fn out_fence(&self, output: OutputId) -> Option<BorrowedFd<'_>> {
        self.held
            .iter()
            .find(|(o, _)| *o == output)
            .map(|(_, fd)| fd.as_fd())
    }

    /// Takes the out-fence of the last commit on `output`.
    pub fn take(&mut self, output: OutputId) -> Option<OwnedFd> {
        let index = self.held.iter().position(|(o, _)| *o == output)?;
        Some(self.held.swap_remove(index).1)
    }

    /// How many out-fences are kept (at most one per output).
    pub fn held(&self) -> usize {
        self.held.len()
    }
}

impl DrmBackend {
    /// Makes a CRTC without `OUT_FENCE_PTR` refuse frames for `output`: a
    /// frame (`check` or `commit`) on such a CRTC fails with
    /// [`BackendError::Rejected`]. This is the only effect.
    ///
    /// It does not switch the out-fence on. On a real commit
    /// (`Purpose::Commit`) the out-fence is requested wherever the CRTC lists
    /// `OUT_FENCE_PTR`, whether or not this was called, and never on a
    /// `Purpose::Check`. The backend keeps at most one out-fence per output,
    /// until the next successful commit on the output replaces and closes it
    /// or it is taken.
    pub fn require_out_fence(&mut self, output: OutputId, required: bool) {
        self.out_fences.set_required(output, required);
    }

    /// The out-fence (`sync_file`) of the last commit on `output`, kept
    /// until the next successful commit on the output replaces it or it is
    /// taken. It may have signalled already.
    pub fn out_fence(&self, output: OutputId) -> Option<BorrowedFd<'_>> {
        self.out_fences.out_fence(output)
    }

    /// Takes the out-fence of the last commit on `output`, for example to
    /// pass it to a producer as a release fence. It can be taken before or
    /// after the latch is dispatched, until the next successful commit on
    /// the output; after the latch it has signalled.
    pub fn take_out_fence(&mut self, output: OutputId) -> Option<OwnedFd> {
        self.out_fences.take(output)
    }

    /// The out-fence requirements and kept out-fences.
    pub fn out_fences(&self) -> &OutFences {
        &self.out_fences
    }

    /// Adds the `OUT_FENCE_PTR` entry for the frame to `request`.
    pub(crate) fn attach_out_fence(
        &self,
        request: &mut AtomicModeReq,
        frame: &Frame<'_>,
        purpose: Purpose,
    ) -> Result<Option<OutFenceRequest>, BackendError> {
        let out = self
            .out_fences
            .request(&self.fences, frame.output, purpose)?;
        if let Some(out) = &out {
            out.apply(request);
        }
        Ok(out)
    }
}
