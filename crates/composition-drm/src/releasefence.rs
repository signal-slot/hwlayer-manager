//! Release fences for producers: the `OUT_FENCE_PTR` `sync_file` of the
//! commit that takes a buffer off screen, handed out per buffer
//! (`docs/sync-fences.md` §3.2 and §3.4, `docs/fences/out-fence-request.md`).
//!
//! The engine (composition-core `presentation.rs`) releases a buffer at the
//! latch of the submission that replaced it, once no output shows it or is
//! about to show it. The out-fence of that replacing commit signals at the
//! same latch. So the release fence of each buffer a commit takes off screen
//! is that commit's out-fence: one fence per CRTC per commit, shared by every
//! buffer the commit releases, not one per buffer (§3.4).
//!
//! [`ReleaseFences`] keeps that mapping. It holds a duplicate of the
//! commit's out-fence (one descriptor per commit, shared through an
//! [`Arc`]) and gives each released buffer a reference to it:
//!
//! - **At the replacing commit.** When a commit on an output succeeds, every
//!   buffer the output showed or was about to show that the new frame does
//!   not show, and that no other output shows or is about to show, gets the
//!   commit's out-fence. The producer can take it from then on, before
//!   [`composition_core::DisplayEvent::Released`] arrives, and wait on it
//!   instead of on the event.
//! - **At a latch, for a buffer another output still used.** A buffer also
//!   in use on another output at the replacing commit gets no fence then.
//!   It is released by the latch that finally takes it off every output;
//!   that latch's commit gives it its fence, which has signalled by then.
//! - **At most once.** A buffer's fence is handed out once per release:
//!   [`ReleaseFences::take`] marks it taken, and nothing assigns another
//!   until the buffer is committed again, which also closes a fence that
//!   was never taken.
//! - **No fence.** A commit without an out-fence (the CRTC lacks
//!   `OUT_FENCE_PTR`, or the kernel returned none) gives the buffers it
//!   releases none. `take` then returns `None`. `None` never means "free
//!   now": the buffer is free at its `Released` event, as without fences.
//!   A buffer released because a submission was dropped, an output went
//!   away or the device was lost gets no fence either.
//! - **No leak.** A failed commit changes nothing here (the kernel installed
//!   no descriptor). [`ReleaseFences::clear`] (device lost),
//!   [`ReleaseFences::forget_buffer`] (buffer removed) and dropping the table
//!   close everything still held.
//!
//! The page-flip event stays the latch; nothing here changes when the engine
//! reports a buffer released. Host tests: `tests/release_fence.rs`. Not run
//! on hardware.

use std::io;
use std::os::fd::OwnedFd;
use std::sync::Arc;

use composition_core::{BufferId, OutputId};

/// What one output shows and is about to show, in the kernel's view.
#[derive(Debug)]
struct OutputUse {
    output: OutputId,
    /// Buffers of the last commit that latched.
    current: Vec<BufferId>,
    /// Buffers of the last successful commit not latched yet, with its
    /// out-fence.
    pending: Option<(Vec<BufferId>, Option<Arc<OwnedFd>>)>,
}

/// A buffer's release fence for its current release.
#[derive(Debug)]
enum Release {
    /// Not taken yet; `None` when the releasing commit had no out-fence.
    Fence(Option<Arc<OwnedFd>>),
    /// Handed out already.
    Taken,
}

/// Per-buffer release fences, kept by [`crate::DrmBackend`]; public so that
/// the mapping can be tested without a device.
#[derive(Debug, Default)]
pub struct ReleaseFences {
    outputs: Vec<OutputUse>,
    releases: Vec<(BufferId, Release)>,
}

impl ReleaseFences {
    /// Nothing shown, nothing released.
    pub fn new() -> Self {
        Self::default()
    }

    /// A commit on `output` showing `buffers` succeeded, with `fence` its
    /// out-fence (a descriptor the table now owns) if it had one.
    ///
    /// Buffers it shows lose a release fence they may still hold (closed);
    /// buffers it takes off `output` that no other output uses get `fence`.
    pub fn committed(&mut self, output: OutputId, buffers: &[BufferId], fence: Option<OwnedFd>) {
        let fence = fence.map(Arc::new);
        self.releases.retain(|(b, _)| !buffers.contains(b));
        let index = match self.outputs.iter().position(|o| o.output == output) {
            Some(index) => index,
            None => {
                self.outputs.push(OutputUse {
                    output,
                    current: Vec::new(),
                    pending: None,
                });
                self.outputs.len() - 1
            }
        };
        let slot = &mut self.outputs[index];
        let mut leaving: Vec<BufferId> = slot.current.clone();
        if let Some((old, _)) = slot.pending.take() {
            leaving.extend(old);
        }
        let mut shown = buffers.to_vec();
        shown.sort_unstable_by_key(|b| b.0);
        shown.dedup();
        slot.pending = Some((shown, fence.clone()));
        leaving.retain(|b| !buffers.contains(b));
        leaving.sort_unstable_by_key(|b| b.0);
        leaving.dedup();
        for buffer in leaving {
            // Still in `output`'s current frame until the latch; only the
            // other outputs (and the new frame, which lacks it) count.
            if !self.in_use(buffer, Some(output)) {
                self.assign(buffer, fence.clone());
            }
        }
    }

    /// The commit pending on `output` latched (its page-flip event). A
    /// buffer it takes off screen that no output uses any more and that
    /// has no release yet gets the latched commit's out-fence.
    pub fn latched(&mut self, output: OutputId) {
        let Some(slot) = self.outputs.iter_mut().find(|o| o.output == output) else {
            return;
        };
        let Some((shown, fence)) = slot.pending.take() else {
            return;
        };
        let previous = std::mem::replace(&mut slot.current, shown);
        for buffer in previous {
            if !self.in_use(buffer, None) && !self.has_release(buffer) {
                self.assign(buffer, fence.clone());
            }
        }
    }

    /// Takes the release fence of `buffer`: the out-fence of the commit
    /// that takes it off screen. At most once per release.
    ///
    /// `Ok(None)` when there is none (not released yet, released without
    /// an out-fence, or taken already); the buffer is then free at its
    /// `Released` event. A duplicate is made only when the fence is shared
    /// with other buffers or a pending commit; if that fails the error is
    /// returned and the fence counts as taken.
    pub fn take(&mut self, buffer: BufferId) -> io::Result<Option<OwnedFd>> {
        let Some((_, release)) = self.releases.iter_mut().find(|(b, _)| *b == buffer) else {
            return Ok(None);
        };
        let Release::Fence(fence) = std::mem::replace(release, Release::Taken) else {
            return Ok(None);
        };
        let Some(fence) = fence else {
            return Ok(None);
        };
        match Arc::try_unwrap(fence) {
            Ok(fd) => Ok(Some(fd)),
            Err(shared) => shared.try_clone().map(Some),
        }
    }

    /// Whether `buffer` has a release fence waiting to be taken.
    pub fn has_fence(&self, buffer: BufferId) -> bool {
        self.releases
            .iter()
            .any(|(b, r)| *b == buffer && matches!(r, Release::Fence(Some(_))))
    }

    /// Whether `buffer`'s current release has been handed out.
    pub fn is_taken(&self, buffer: BufferId) -> bool {
        self.releases
            .iter()
            .any(|(b, r)| *b == buffer && matches!(r, Release::Taken))
    }

    /// Number of distinct descriptors the table holds open (shared fences
    /// count once).
    pub fn open_descriptors(&self) -> usize {
        let mut seen: Vec<*const OwnedFd> = Vec::new();
        let pending = self
            .outputs
            .iter()
            .filter_map(|o| o.pending.as_ref().and_then(|(_, f)| f.as_ref()));
        let released = self.releases.iter().filter_map(|(_, r)| match r {
            Release::Fence(Some(f)) => Some(f),
            _ => None,
        });
        for fence in pending.chain(released) {
            let p = Arc::as_ptr(fence);
            if !seen.contains(&p) {
                seen.push(p);
            }
        }
        seen.len()
    }

    /// `buffer` is gone (removed from the backend): its release is closed.
    pub fn forget_buffer(&mut self, buffer: BufferId) {
        self.releases.retain(|(b, _)| *b != buffer);
        for slot in &mut self.outputs {
            slot.current.retain(|b| *b != buffer);
            if let Some((shown, _)) = &mut slot.pending {
                shown.retain(|b| *b != buffer);
            }
        }
    }

    /// The display is gone: closes every fence and forgets what was shown.
    pub fn clear(&mut self) {
        self.outputs.clear();
        self.releases.clear();
    }

    /// Whether an output shows or is about to show `buffer`; for `except`,
    /// only what it is about to show counts.
    fn in_use(&self, buffer: BufferId, except: Option<OutputId>) -> bool {
        self.outputs.iter().any(|o| {
            (Some(o.output) != except && o.current.contains(&buffer))
                || o.pending
                    .as_ref()
                    .is_some_and(|(shown, _)| shown.contains(&buffer))
        })
    }

    fn has_release(&self, buffer: BufferId) -> bool {
        self.releases.iter().any(|(b, _)| *b == buffer)
    }

    fn assign(&mut self, buffer: BufferId, fence: Option<Arc<OwnedFd>>) {
        if !self.has_release(buffer) {
            self.releases.push((buffer, Release::Fence(fence)));
        }
    }
}

impl crate::DrmBackend {
    /// Takes the release fence of `buffer`: a `sync_file` that signals when
    /// the display stops reading it, which is the out-fence of the commit
    /// that takes it off screen (one per CRTC per commit, shared by every
    /// buffer that commit releases).
    ///
    /// Call it when the engine reports
    /// [`composition_core::DisplayEvent::Released`] for the buffer (the
    /// fence has signalled then), or earlier, once the replacing frame has
    /// been committed, to wait on the fence instead of the event. Each
    /// release hands out its fence at most once. `Ok(None)`: no fence (not
    /// released yet, the CRTC lacks `OUT_FENCE_PTR`, released by a dropped
    /// submission or a lost device, or taken already); the buffer is then
    /// free at its `Released` event. An error is a failed duplicate
    /// (`EMFILE`, say); the fence then counts as taken.
    pub fn take_release_fence(&mut self, buffer: BufferId) -> io::Result<Option<OwnedFd>> {
        self.release_fences.take(buffer)
    }

    /// The release-fence bookkeeping.
    pub fn release_fences(&self) -> &ReleaseFences {
        &self.release_fences
    }
}
