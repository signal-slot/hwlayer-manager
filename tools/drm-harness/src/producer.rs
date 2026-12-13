//! External producers: buffers supplied by separate processes.
//!
//! With `--producers external` the harness spawns one producer per layer
//! (`drm-harness producer`, the same binary). A producer opens the device
//! node without becoming DRM master, allocates its own dumb buffers, draws
//! them, exports them as PRIME DMA-BUF descriptors and sends them with
//! their metadata over a `SOCK_SEQPACKET` socket (the producer's standard
//! input). The harness imports them with `DrmBackend::import_dmabuf`.
//!
//! Ownership is explicit: a buffer the producer has sent is lent to the
//! harness, and the producer refuses to draw into it until the harness has
//! sent `Released` for it, which the harness does when the engine reports
//! the buffer released (after a later frame has latched).
//!
//! **Release fence.** `Released` carries the buffer's release fence as
//! `SCM_RIGHTS` when the backend has one
//! (`DrmBackend::take_release_fence`: the `OUT_FENCE_PTR` `sync_file` of the
//! commit that took the buffer off screen, see
//! `composition_drm::releasefence`). The producer keeps it and, before it
//! next draws into the buffer, waits until the fence is readable (signalled),
//! at most [`RELEASE_FENCE_WAIT`]; a fence still unsignalled then makes the
//! draw a refusal. Each such fence is reported as a `release_fence` record.
//! Without a fence `Released` is sent as before and the buffer is free at
//! once.
//!
//! **Why the fence has signalled on receipt by default.** The harness sends
//! `Released` from `Session::drain`, when the engine reports
//! `DisplayEvent::Released` for the buffer. The engine reports that at the
//! latch (page flip) of the commit that replaced the buffer, and the
//! replacing commit's `OUT_FENCE_PTR` fence, which is the release fence,
//! signals at that same latch. So by the time `Released` is sent the fence
//! has signalled: every `release_fence` record says
//! `signalled_on_receipt=yes` and the producer's wait returns at once.
//!
//! **`--early-release`.** `DrmBackend::take_release_fence` hands the fence
//! out from the moment the replacing commit succeeded. With
//! `--producers external --early-release` the harness, right after
//! `Engine::commit` returns and before it waits for the latch, takes the
//! release fence of every lent producer buffer the commit takes off screen
//! and sends `Released` with it at once ([`Producers::release_early`]). The
//! engine's own `Released` event for such a buffer, later, sends nothing
//! more: the ledger keeps one release per buffer per display cycle. A buffer
//! without a fence then (`Ok(None)`: no `OUT_FENCE_PTR`, nothing assigned)
//! is released at the event, as without the option. The producer, started
//! with `--early-release` too, waits on such a fence as soon as it has
//! acknowledged the release (a producer that renders into a buffer as soon
//! as it gets it back), instead of at the next draw; the fence is normally
//! still unsignalled then, so the wait is a real one. The
//! `release_fence_wait` record says whether the fence was still pending when
//! the wait started (`was_pending`, a zero-timeout poll just before it), and
//! the `producers` record counts the early releases (`early_releases`) and
//! names the mode (`early_release=on|off`).
//!
//! # Wire format
//!
//! One message per packet, little-endian, first byte the message type.
//! Rectangles are `x: i32, y: i32, width: u32, height: u32`.
//!
//! | type | message | fields |
//! |------|---------|--------|
//! | 0x01 | `Alloc` | buffer u32, width u32, height u32, format u32, ops |
//! | 0x02 | `Draw` | buffer u32, ops |
//! | 0x03 | `Released` (+ release fence, if any) | buffer u32 |
//! | 0x04 | `Checksum` | buffer u32 |
//! | 0x05 | `Quit` | |
//! | 0x81 | `Buffer` (+ DMA-BUF fd) | buffer u32, width u32, height u32, format u32, modifier u64, offset u32, pitch u32 |
//! | 0x82 | `Drawn` | buffer u32, draw_us u32 |
//! | 0x83 | `Ack` | buffer u32 |
//! | 0x84 | `Sum` | buffer u32, value u64 |
//! | 0x85 | `Failed` | UTF-8 text to the end |
//! | 0x86 | `Bye` | allocs u32, draws u32, releases u32, refused u32 |
//!
//! `ops` is a count (u16) followed by that many steps: 0x01 fill (rect,
//! colour u32), 0x02 border (rect, thickness u32, colour u32), 0x03
//! checker (rect, cell u32, a u32, b u32).

use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use composition_core::{BufferId, BufferInfo, Modifier, PixelFormat, Rect, Size};
use composition_drm::Card;
use drm::buffer::{Buffer as _, DrmFourcc};
use drm::control::dumbbuffer::DumbBuffer;
use drm::control::Device as ControlDevice;
use drm::Device as BasicDevice;

use crate::draw::{self, Op};
use crate::record::Record;
use crate::stats::micros;
use crate::wire;

/// Largest message on the wire.
pub const MAX_MESSAGE: usize = 4096;
/// How long a producer waits for a buffer's release fence before drawing.
pub const RELEASE_FENCE_WAIT: Duration = Duration::from_secs(1);
/// Most drawing steps in one message.
pub const MAX_OPS: usize = 128;
/// How long the harness waits for a producer's reply.
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(10);

/// Problems producers reported when they were stopped (refused requests,
/// unclean exits), over the life of the harness. A scenario fails if this
/// grew while it ran.
pub static PROBLEMS: AtomicU32 = AtomicU32::new(0);

/// A message of the producer protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// Harness → producer: allocate `buffer`, draw `ops`, send it.
    Alloc {
        /// Buffer id, chosen by the harness.
        buffer: u32,
        /// Size in pixels.
        size: Size,
        /// FourCC.
        format: u32,
        /// What to draw.
        ops: Vec<Op>,
    },
    /// Harness → producer: draw into a released buffer, lend it again.
    Draw {
        /// Buffer id.
        buffer: u32,
        /// What to draw.
        ops: Vec<Op>,
    },
    /// Harness → producer: the display no longer reads `buffer`, or will
    /// not once the release fence attached (if any) has signalled.
    Released {
        /// Buffer id.
        buffer: u32,
    },
    /// Harness → producer: checksum of the visible bytes of `buffer`.
    Checksum {
        /// Buffer id.
        buffer: u32,
    },
    /// Harness → producer: exit.
    Quit,
    /// Producer → harness: the buffer, its DMA-BUF attached.
    Buffer {
        /// Buffer id.
        buffer: u32,
        /// Size in pixels.
        size: Size,
        /// FourCC.
        format: u32,
        /// Format modifier.
        modifier: u64,
        /// Offset of the first byte in the DMA-BUF.
        offset: u32,
        /// Bytes per row.
        pitch: u32,
    },
    /// Producer → harness: drawn, lent again.
    Drawn {
        /// Buffer id.
        buffer: u32,
        /// Time spent drawing, in microseconds.
        draw_us: u32,
    },
    /// Producer → harness: release noted.
    Ack {
        /// Buffer id.
        buffer: u32,
    },
    /// Producer → harness: checksum.
    Sum {
        /// Buffer id.
        buffer: u32,
        /// FNV-1a of the visible bytes.
        value: u64,
    },
    /// Producer → harness: the request failed.
    Failed(String),
    /// Producer → harness: counters, sent before exiting.
    Bye {
        /// Buffers allocated.
        allocs: u32,
        /// Redraws.
        draws: u32,
        /// Releases received.
        releases: u32,
        /// Requests refused (drawing into a lent buffer, double release).
        refused: u32,
    },
}

fn bad(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

struct Writer(Vec<u8>);

impl Writer {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn rect(&mut self, r: Rect) {
        self.i32(r.x);
        self.i32(r.y);
        self.u32(r.width);
        self.u32(r.height);
    }
    fn ops(&mut self, ops: &[Op]) {
        self.u16(ops.len() as u16);
        for op in ops {
            match *op {
                Op::Fill { rect, colour } => {
                    self.u8(1);
                    self.rect(rect);
                    self.u32(colour);
                }
                Op::Border {
                    rect,
                    thickness,
                    colour,
                } => {
                    self.u8(2);
                    self.rect(rect);
                    self.u32(thickness);
                    self.u32(colour);
                }
                Op::Checker { rect, cell, a, b } => {
                    self.u8(3);
                    self.rect(rect);
                    self.u32(cell);
                    self.u32(a);
                    self.u32(b);
                }
            }
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        if self.0.len() < N {
            return Err(bad("message too short"));
        }
        let (head, rest) = self.0.split_at(N);
        self.0 = rest;
        Ok(head.try_into().expect("split at N"))
    }
    fn u8(&mut self) -> io::Result<u8> {
        Ok(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> io::Result<u16> {
        Ok(u16::from_le_bytes(self.take()?))
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take()?))
    }
    fn i32(&mut self) -> io::Result<i32> {
        Ok(i32::from_le_bytes(self.take()?))
    }
    fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.take()?))
    }
    fn rect(&mut self) -> io::Result<Rect> {
        Ok(Rect::new(
            self.i32()?,
            self.i32()?,
            self.u32()?,
            self.u32()?,
        ))
    }
    fn size(&mut self) -> io::Result<Size> {
        Ok(Size::new(self.u32()?, self.u32()?))
    }
    fn ops(&mut self) -> io::Result<Vec<Op>> {
        let count = self.u16()? as usize;
        if count > MAX_OPS {
            return Err(bad(format!("{count} drawing steps, at most {MAX_OPS}")));
        }
        let mut ops = Vec::with_capacity(count);
        for _ in 0..count {
            ops.push(match self.u8()? {
                1 => Op::Fill {
                    rect: self.rect()?,
                    colour: self.u32()?,
                },
                2 => Op::Border {
                    rect: self.rect()?,
                    thickness: self.u32()?,
                    colour: self.u32()?,
                },
                3 => Op::Checker {
                    rect: self.rect()?,
                    cell: self.u32()?,
                    a: self.u32()?,
                    b: self.u32()?,
                },
                tag => return Err(bad(format!("unknown drawing step {tag:#04x}"))),
            });
        }
        Ok(ops)
    }
    fn end(&self) -> io::Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(bad(format!("{} bytes after the message", self.0.len())))
        }
    }
}

impl Message {
    /// The message as sent.
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let mut w = Writer(Vec::with_capacity(64));
        match self {
            Message::Alloc {
                buffer,
                size,
                format,
                ops,
            } => {
                w.u8(0x01);
                w.u32(*buffer);
                w.u32(size.width);
                w.u32(size.height);
                w.u32(*format);
                check_ops(ops)?;
                w.ops(ops);
            }
            Message::Draw { buffer, ops } => {
                w.u8(0x02);
                w.u32(*buffer);
                check_ops(ops)?;
                w.ops(ops);
            }
            Message::Released { buffer } => {
                w.u8(0x03);
                w.u32(*buffer);
            }
            Message::Checksum { buffer } => {
                w.u8(0x04);
                w.u32(*buffer);
            }
            Message::Quit => w.u8(0x05),
            Message::Buffer {
                buffer,
                size,
                format,
                modifier,
                offset,
                pitch,
            } => {
                w.u8(0x81);
                w.u32(*buffer);
                w.u32(size.width);
                w.u32(size.height);
                w.u32(*format);
                w.u64(*modifier);
                w.u32(*offset);
                w.u32(*pitch);
            }
            Message::Drawn { buffer, draw_us } => {
                w.u8(0x82);
                w.u32(*buffer);
                w.u32(*draw_us);
            }
            Message::Ack { buffer } => {
                w.u8(0x83);
                w.u32(*buffer);
            }
            Message::Sum { buffer, value } => {
                w.u8(0x84);
                w.u32(*buffer);
                w.u64(*value);
            }
            Message::Failed(text) => {
                w.u8(0x85);
                let mut end = text.len().min(MAX_MESSAGE - 1);
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                w.0.extend_from_slice(&text.as_bytes()[..end]);
            }
            Message::Bye {
                allocs,
                draws,
                releases,
                refused,
            } => {
                w.u8(0x86);
                w.u32(*allocs);
                w.u32(*draws);
                w.u32(*releases);
                w.u32(*refused);
            }
        }
        if w.0.len() > MAX_MESSAGE {
            return Err(bad("message too long"));
        }
        Ok(w.0)
    }

    /// Parses a message.
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let mut r = Reader(bytes);
        let message = match r.u8()? {
            0x01 => Message::Alloc {
                buffer: r.u32()?,
                size: r.size()?,
                format: r.u32()?,
                ops: r.ops()?,
            },
            0x02 => Message::Draw {
                buffer: r.u32()?,
                ops: r.ops()?,
            },
            0x03 => Message::Released { buffer: r.u32()? },
            0x04 => Message::Checksum { buffer: r.u32()? },
            0x05 => Message::Quit,
            0x81 => Message::Buffer {
                buffer: r.u32()?,
                size: r.size()?,
                format: r.u32()?,
                modifier: r.u64()?,
                offset: r.u32()?,
                pitch: r.u32()?,
            },
            0x82 => Message::Drawn {
                buffer: r.u32()?,
                draw_us: r.u32()?,
            },
            0x83 => Message::Ack { buffer: r.u32()? },
            0x84 => Message::Sum {
                buffer: r.u32()?,
                value: r.u64()?,
            },
            0x85 => {
                let text = String::from_utf8_lossy(r.0).into_owned();
                r.0 = &[];
                Message::Failed(text)
            }
            0x86 => Message::Bye {
                allocs: r.u32()?,
                draws: r.u32()?,
                releases: r.u32()?,
                refused: r.u32()?,
            },
            tag => return Err(bad(format!("unknown message type {tag:#04x}"))),
        };
        r.end()?;
        Ok(message)
    }
}

/// Waits at most `timeout` until `fd` is readable; a `sync_file` is
/// readable once its fence has signalled. Interrupted waits are retried with
/// the time left.
fn wait_readable(fd: BorrowedFd<'_>, timeout: Duration) -> io::Result<bool> {
    use rustix::event::{poll, PollFd, PollFlags, Timespec};
    let deadline = Instant::now() + timeout;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let mut fds = [PollFd::new(&fd, PollFlags::IN)];
        let spec = Timespec {
            tv_sec: left.as_secs() as i64,
            tv_nsec: i64::from(left.subsec_nanos()),
        };
        match poll(&mut fds, Some(&spec)) {
            Ok(_) => {
                let revents = fds[0].revents();
                if revents.intersects(PollFlags::ERR | PollFlags::NVAL) {
                    return Err(bad(format!("release fence: poll revents {revents:?}")));
                }
                if revents.contains(PollFlags::IN) {
                    return Ok(true);
                }
                if left.is_zero() {
                    return Ok(false);
                }
            }
            Err(rustix::io::Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
}

fn check_ops(ops: &[Op]) -> io::Result<()> {
    if ops.len() > MAX_OPS {
        return Err(bad(format!(
            "{} drawing steps, at most {MAX_OPS}",
            ops.len()
        )));
    }
    Ok(())
}

/// Sends `message`, with `fd` attached if given.
pub fn send(
    socket: BorrowedFd<'_>,
    message: &Message,
    fd: Option<BorrowedFd<'_>>,
) -> io::Result<()> {
    wire::send(socket, &message.encode()?, fd)
}

/// Receives one message and the descriptors that came with it. `None` is
/// the end of the stream.
pub fn recv(socket: BorrowedFd<'_>) -> io::Result<Option<(Message, Vec<OwnedFd>)>> {
    let mut buf = vec![0u8; MAX_MESSAGE];
    let received = wire::recv(socket, &mut buf)?;
    if received.len == 0 {
        return Ok(None);
    }
    Ok(Some((Message::decode(&buf[..received.len])?, received.fds)))
}

// ---------------------------------------------------------------------------
// The producer process.
// ---------------------------------------------------------------------------

struct Owned {
    dumb: DumbBuffer,
    size: Size,
}

/// Why a [`Lending`] request is refused.
#[derive(Debug, PartialEq, Eq)]
enum LendError {
    Unknown,
    /// Drawing into a buffer that is lent to the harness.
    Lent,
    /// Releasing a buffer that is not lent.
    NotLent,
}

/// The producer's pure lend/release bookkeeping: a buffer is lent from
/// allocation or draw until the harness reports a release.
#[derive(Default)]
struct Lending {
    lent: HashMap<u32, bool>,
}

impl Lending {
    /// A new buffer starts lent. False if `buffer` exists.
    fn add(&mut self, buffer: u32) -> bool {
        self.lent.insert(buffer, true).is_none()
    }

    /// Whether `buffer` may be drawn now.
    fn check_drawable(&self, buffer: u32) -> Result<(), LendError> {
        match self.lent.get(&buffer) {
            None => Err(LendError::Unknown),
            Some(true) => Err(LendError::Lent),
            Some(false) => Ok(()),
        }
    }

    /// A draw was done: the buffer is lent again.
    fn lend(&mut self, buffer: u32) {
        self.lent.insert(buffer, true);
    }

    fn release(&mut self, buffer: u32) -> Result<(), LendError> {
        match self.lent.get_mut(&buffer) {
            None => Err(LendError::Unknown),
            Some(lent) if !*lent => Err(LendError::NotLent),
            Some(lent) => {
                *lent = false;
                Ok(())
            }
        }
    }

    #[cfg(test)]
    fn lent_count(&self) -> usize {
        self.lent.values().filter(|l| **l).count()
    }
}

/// The harness side's pure bookkeeping of lent buffers (see [`Producers`]).
#[derive(Default)]
struct Ledger {
    lent: HashSet<BufferId>,
    releases_sent: u32,
    /// Releases that carried a release fence.
    release_fences_sent: u32,
    returned_unshown: u32,
    /// Buffers released early (before the latch) whose engine `Released`
    /// event has not come yet: that event sends nothing more.
    early: HashSet<BufferId>,
    /// Releases sent before the latch (`--early-release`).
    early_releases: u32,
}

impl Ledger {
    /// A buffer was supplied (allocated and drawn): it is lent.
    fn supplied(&mut self, buffer: BufferId) {
        self.lent.insert(buffer);
    }

    /// Whether a draw must first hand the buffer back (never shown).
    fn needs_return(&self, buffer: BufferId) -> bool {
        self.lent.contains(&buffer)
    }

    /// The producer acknowledged a release.
    fn released(&mut self, buffer: BufferId) {
        self.lent.remove(&buffer);
        self.releases_sent += 1;
    }

    /// A never-shown buffer was handed back before a redraw.
    fn returned(&mut self) {
        self.returned_unshown += 1;
    }

    /// A draw was done: lent again. A new display cycle starts, so an
    /// early release still waiting for its event is forgotten.
    fn drawn(&mut self, buffer: BufferId) {
        self.lent.insert(buffer);
        self.early.remove(&buffer);
    }

    /// Buffers a commit showing `shown` may take off screen: lent (supplied
    /// or drawn, not released since) and not in the new frame. In id order.
    fn early_candidates(&self, shown: &[BufferId]) -> Vec<BufferId> {
        let mut candidates: Vec<BufferId> = self
            .lent
            .iter()
            .copied()
            .filter(|b| !shown.contains(b))
            .collect();
        candidates.sort_unstable_by_key(|b| b.0);
        candidates
    }

    /// The release just acknowledged ([`Ledger::released`]) was sent before
    /// the latch: the engine's event for it sends nothing more.
    fn sent_early(&mut self, buffer: BufferId) {
        self.early.insert(buffer);
        self.early_releases += 1;
    }

    /// The engine reported `buffer` released: whether `Released` must be
    /// sent now. False (once) if it was sent early already.
    fn release_at_event(&mut self, buffer: BufferId) -> bool {
        !self.early.remove(&buffer)
    }
}

/// [`plan_early`]'s answer: buffers to release now with their fences, and
/// fences that could not be taken.
type EarlyPlan = (Vec<(BufferId, OwnedFd)>, Vec<(BufferId, io::Error)>);

/// What the early-release path does after a commit showing `shown`: the
/// buffers to release now with their fences, and the fences that could not
/// be taken (`take` failed). A candidate without a fence (`Ok(None)`) is
/// left for the engine's `Released` event.
fn plan_early(
    ledger: &Ledger,
    shown: &[BufferId],
    mut take: impl FnMut(BufferId) -> io::Result<Option<OwnedFd>>,
) -> EarlyPlan {
    let mut now = Vec::new();
    let mut errors = Vec::new();
    for buffer in ledger.early_candidates(shown) {
        match take(buffer) {
            Ok(Some(fence)) => now.push((buffer, fence)),
            Ok(None) => {}
            Err(e) => errors.push((buffer, e)),
        }
    }
    (now, errors)
}

/// The harness's summary record.
fn summary_record(ledger: &Ledger, problems: u32, early_release: bool) -> Record {
    Record::new("producers")
        .field("releases_passed_on", ledger.releases_sent)
        .field("release_fences_passed_on", ledger.release_fences_sent)
        .field("returned_unshown", ledger.returned_unshown)
        .field("problems", problems)
        .field("early_releases", ledger.early_releases)
        .field("early_release", if early_release { "on" } else { "off" })
}

/// One wait of a producer on a release fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FenceWait {
    /// Unsignalled when the wait started (a zero-timeout poll just before).
    was_pending: bool,
    /// Signalled when the wait ended.
    signalled: bool,
    /// Time spent waiting.
    wait_us: u64,
}

impl FenceWait {
    /// Waits at most `timeout` for `fence` to signal.
    fn wait(fence: BorrowedFd<'_>, timeout: Duration) -> io::Result<Self> {
        let was_pending = !wait_readable(fence, Duration::ZERO)?;
        let start = Instant::now();
        let signalled = wait_readable(fence, timeout)?;
        Ok(Self {
            was_pending,
            signalled,
            wait_us: micros(start.elapsed()),
        })
    }

    fn record(&self, buffer: u32) -> Record {
        let yes_no = |b: bool| if b { "yes" } else { "no" };
        Record::new("release_fence_wait")
            .field("buffer", buffer)
            .field("signalled", yes_no(self.signalled))
            .field("wait_us", self.wait_us)
            .field("was_pending", yes_no(self.was_pending))
    }
}

/// What a producer counts.
#[derive(Default)]
struct Counters {
    allocs: u32,
    draws: u32,
    releases: u32,
    refused: u32,
}

/// The producer's side of its buffers.
struct Producer {
    card: Card,
    buffers: HashMap<u32, Owned>,
    lending: Lending,
    counters: Counters,
    /// Release fences received with `Released`, until the next draw.
    release_fences: HashMap<u32, OwnedFd>,
    /// `--early-release`: wait on a release fence as soon as the release is
    /// acknowledged, not at the next draw.
    early_release: bool,
}

impl Producer {
    fn alloc(
        &mut self,
        buffer: u32,
        size: Size,
        format: u32,
        ops: &[Op],
    ) -> io::Result<(Message, OwnedFd)> {
        if self.buffers.contains_key(&buffer) {
            return Err(bad(format!("buffer {buffer} exists")));
        }
        let fourcc = DrmFourcc::try_from(format).map_err(|_| bad("unknown fourcc"))?;
        if !matches!(
            fourcc,
            DrmFourcc::Xrgb8888 | DrmFourcc::Argb8888 | DrmFourcc::Xbgr8888 | DrmFourcc::Abgr8888
        ) {
            return Err(bad(format!("producer draws 32-bit RGB only, not {fourcc}")));
        }
        let mut dumb = self
            .card
            .create_dumb_buffer((size.width, size.height), fourcc, 32)?;
        let pitch = dumb.pitch();
        let drawn = self.card.map_dumb_buffer(&mut dumb).map(|mut map| {
            draw::apply(map.as_mut(), pitch as usize, ops);
        });
        let flags = (rustix::fs::OFlags::CLOEXEC | rustix::fs::OFlags::RDWR).bits();
        let exported = drawn.and_then(|()| self.card.buffer_to_prime_fd(dumb.handle(), flags));
        let fd = match exported {
            Ok(fd) => fd,
            Err(error) => {
                let _ = self.card.destroy_dumb_buffer(dumb);
                return Err(error);
            }
        };
        self.buffers.insert(buffer, Owned { dumb, size });
        self.lending.add(buffer);
        self.counters.allocs += 1;
        Ok((
            Message::Buffer {
                buffer,
                size,
                format,
                modifier: Modifier::LINEAR.0,
                offset: 0,
                pitch,
            },
            fd,
        ))
    }

    fn draw(&mut self, buffer: u32, ops: &[Op]) -> io::Result<Message> {
        match self.lending.check_drawable(buffer) {
            Ok(()) => {}
            Err(LendError::Lent) => {
                self.counters.refused += 1;
                return Err(bad(format!(
                    "buffer {buffer} is lent to the harness: no release seen, not drawing"
                )));
            }
            Err(_) => return Err(bad(format!("no buffer {buffer}"))),
        }
        if let Some(fence) = self.release_fences.remove(&buffer) {
            let wait = FenceWait::wait(fence.as_fd(), RELEASE_FENCE_WAIT)?;
            wait.record(buffer).emit();
            if !wait.signalled {
                self.counters.refused += 1;
                return Err(bad(format!(
                    "buffer {buffer}: release fence unsignalled after {} ms, not drawing",
                    RELEASE_FENCE_WAIT.as_millis()
                )));
            }
        }
        let owned = self
            .buffers
            .get_mut(&buffer)
            .ok_or_else(|| bad(format!("no buffer {buffer}")))?;
        let start = Instant::now();
        let pitch = owned.dumb.pitch() as usize;
        let mut map = self.card.map_dumb_buffer(&mut owned.dumb)?;
        draw::apply(map.as_mut(), pitch, ops);
        drop(map);
        self.lending.lend(buffer);
        self.counters.draws += 1;
        Ok(Message::Drawn {
            buffer,
            draw_us: micros(start.elapsed()).min(u64::from(u32::MAX)) as u32,
        })
    }

    fn released(&mut self, buffer: u32, fence: Option<OwnedFd>) -> io::Result<Message> {
        let (reply, record) = self.note_release(buffer, fence)?;
        if let Some(record) = record {
            record.emit();
        }
        Ok(reply)
    }

    /// [`Producer::released`], returning the `release_fence` record instead
    /// of printing it.
    fn note_release(
        &mut self,
        buffer: u32,
        fence: Option<OwnedFd>,
    ) -> io::Result<(Message, Option<Record>)> {
        match self.lending.release(buffer) {
            Ok(()) => {}
            Err(LendError::NotLent) => {
                self.counters.refused += 1;
                return Err(bad(format!("buffer {buffer} released twice")));
            }
            Err(_) => return Err(bad(format!("no buffer {buffer}"))),
        }
        let mut record = None;
        if let Some(fence) = fence {
            let signalled = wait_readable(fence.as_fd(), Duration::ZERO)?;
            record = Some(
                Record::new("release_fence")
                    .field("buffer", buffer)
                    .field("signalled_on_receipt", if signalled { "yes" } else { "no" }),
            );
            self.release_fences.insert(buffer, fence);
        }
        self.counters.releases += 1;
        Ok((Message::Ack { buffer }, record))
    }

    /// `--early-release`, once a release is acknowledged: waits on the
    /// buffer's release fence now, as a producer that renders into the
    /// buffer as soon as it gets it back would, and returns the wait's
    /// record. A signalled fence is used up (the next draw does not wait);
    /// one still unsignalled after [`RELEASE_FENCE_WAIT`] is a refusal and
    /// stays, so that the next draw waits again. Nothing to do without a
    /// fence or without the option.
    fn settle_release_fence(&mut self, buffer: u32) -> io::Result<Option<Record>> {
        if !self.early_release {
            return Ok(None);
        }
        let Some(fence) = self.release_fences.remove(&buffer) else {
            return Ok(None);
        };
        let wait = FenceWait::wait(fence.as_fd(), RELEASE_FENCE_WAIT)?;
        if !wait.signalled {
            self.counters.refused += 1;
            self.release_fences.insert(buffer, fence);
        }
        Ok(Some(wait.record(buffer)))
    }

    fn checksum(&mut self, buffer: u32) -> io::Result<Message> {
        let owned = self
            .buffers
            .get_mut(&buffer)
            .ok_or_else(|| bad(format!("no buffer {buffer}")))?;
        let pitch = owned.dumb.pitch() as usize;
        let size = owned.size;
        let map = self.card.map_dumb_buffer(&mut owned.dumb)?;
        let value = draw::checksum(map.as_ref(), pitch, size.width, size.height);
        Ok(Message::Sum { buffer, value })
    }
}

/// `drm-harness producer`: serves the harness on standard input.
/// With `early_release` it waits on a release fence as soon as it has
/// acknowledged the release (see the module doc).
pub fn run_producer(device: &Path, layer: u32, early_release: bool) -> Result<(), String> {
    let socket = std::io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .map_err(|e| format!("standard input: {e}"))?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(device)
        .map_err(|e| format!("open {}: {e}", device.display()))?;
    let card = Card::from_fd(OwnedFd::from(file));
    // Opening a device nobody is master of makes the opener master: give it
    // up, a producer only allocates.
    let dropped_master = card.release_master_lock().is_ok();
    Record::new("producer")
        .field("layer", layer)
        .field("pid", std::process::id())
        .field("device", device.display())
        .field(
            "was_master",
            if dropped_master { "yes-dropped" } else { "no" },
        )
        .emit();
    let mut producer = Producer {
        card,
        buffers: HashMap::new(),
        lending: Lending::default(),
        counters: Counters::default(),
        release_fences: HashMap::new(),
        early_release,
    };
    loop {
        let Some((message, fds)) = recv(socket.as_fd()).map_err(|e| format!("receive: {e}"))?
        else {
            break;
        };
        let settle = match &message {
            Message::Released { buffer } if early_release => Some(*buffer),
            _ => None,
        };
        let (reply, fd) = match message {
            Message::Alloc {
                buffer,
                size,
                format,
                ops,
            } => match producer.alloc(buffer, size, format, &ops) {
                Ok((reply, fd)) => (reply, Some(fd)),
                Err(e) => (Message::Failed(format!("alloc {buffer}: {e}")), None),
            },
            Message::Draw { buffer, ops } => (
                producer
                    .draw(buffer, &ops)
                    .unwrap_or_else(|e| Message::Failed(format!("draw: {e}"))),
                None,
            ),
            Message::Released { buffer } => (
                producer
                    .released(buffer, fds.into_iter().next())
                    .unwrap_or_else(|e| Message::Failed(format!("release: {e}"))),
                None,
            ),
            Message::Checksum { buffer } => (
                producer
                    .checksum(buffer)
                    .unwrap_or_else(|e| Message::Failed(format!("checksum: {e}"))),
                None,
            ),
            Message::Quit => break,
            other => (Message::Failed(format!("not a request: {other:?}")), None),
        };
        let acked = matches!(reply, Message::Ack { .. });
        send(socket.as_fd(), &reply, fd.as_ref().map(|f| f.as_fd()))
            .map_err(|e| format!("send: {e}"))?;
        if let (Some(buffer), true) = (settle, acked) {
            // The harness goes on once it has the Ack; the wait is ours.
            match producer.settle_release_fence(buffer) {
                Ok(Some(record)) => record.emit(),
                Ok(None) => {}
                Err(e) => {
                    producer.counters.refused += 1;
                    Record::new("release_fence_wait_error")
                        .field("buffer", buffer)
                        .field("error", e)
                        .emit();
                }
            }
        }
    }
    let c = &producer.counters;
    let _ = send(
        socket.as_fd(),
        &Message::Bye {
            allocs: c.allocs,
            draws: c.draws,
            releases: c.releases,
            refused: c.refused,
        },
        None,
    );
    for (_, owned) in producer.buffers.drain() {
        let _ = producer.card.destroy_dumb_buffer(owned.dumb);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The harness's side.
// ---------------------------------------------------------------------------

/// A buffer received from a producer.
pub struct Supplied {
    /// The DMA-BUF.
    pub fd: OwnedFd,
    /// Offset of the first byte.
    pub offset: u32,
    /// Bytes per row.
    pub pitch: u32,
    /// Metadata as the producer reported it.
    pub info: BufferInfo,
}

struct Process {
    layer: usize,
    child: Child,
    socket: OwnedFd,
}

/// The producer processes of one session, one per layer, started on first
/// use.
pub struct Producers {
    device: PathBuf,
    processes: Vec<Process>,
    owner: HashMap<BufferId, usize>,
    /// Buffers the producers consider lent, and the release counts
    /// (notices sent; of those, buffers handed back never shown).
    ledger: Ledger,
    /// `--early-release`: release fences are passed on right after the
    /// replacing commit, before its latch.
    early_release: bool,
}

impl Producers {
    /// Producers that will open `device`.
    pub fn new(device: PathBuf) -> Self {
        Self {
            device,
            processes: Vec::new(),
            owner: HashMap::new(),
            ledger: Ledger::default(),
            early_release: false,
        }
    }

    /// `--early-release`: see the module doc.
    pub fn with_early_release(mut self, on: bool) -> Self {
        self.early_release = on;
        self
    }

    fn process(&mut self, layer: usize) -> Result<&Process, String> {
        if let Some(index) = self.processes.iter().position(|p| p.layer == layer) {
            return Ok(&self.processes[index]);
        }
        let (ours, theirs) = wire::seqpacket_pair().map_err(|e| format!("socketpair: {e}"))?;
        wire::set_receive_timeout(ours.as_fd(), REPLY_TIMEOUT)
            .map_err(|e| format!("socket timeout: {e}"))?;
        let exe = std::env::current_exe().map_err(|e| format!("own executable: {e}"))?;
        let child = Command::new(exe)
            .arg("producer")
            .arg("--device")
            .arg(&self.device)
            .arg("--layer")
            .arg(layer.to_string())
            .args(self.early_release.then_some("--early-release"))
            .stdin(Stdio::from(theirs))
            .spawn()
            .map_err(|e| format!("spawn producer: {e}"))?;
        Record::new("producer_spawned")
            .field("layer", layer)
            .field("pid", child.id())
            .emit();
        self.processes.push(Process {
            layer,
            child,
            socket: ours,
        });
        Ok(self.processes.last().expect("just pushed"))
    }

    fn ask(&self, index: usize, message: &Message) -> Result<(Message, Vec<OwnedFd>), String> {
        self.ask_with(index, message, None)
    }

    /// [`Producers::ask`] with `fd` attached to the request.
    fn ask_with(
        &self,
        index: usize,
        message: &Message,
        fd: Option<BorrowedFd<'_>>,
    ) -> Result<(Message, Vec<OwnedFd>), String> {
        let process = &self.processes[index];
        let socket = process.socket.as_fd();
        send(socket, message, fd).map_err(|e| format!("producer {}: send: {e}", process.layer))?;
        match recv(socket) {
            Ok(Some((Message::Failed(text), _))) => {
                Err(format!("producer {}: {text}", process.layer))
            }
            Ok(Some(reply)) => Ok(reply),
            Ok(None) => Err(format!("producer {}: exited", process.layer)),
            Err(e) => Err(format!("producer {}: receive: {e}", process.layer)),
        }
    }

    fn index_of(&self, buffer: BufferId) -> Result<usize, String> {
        let layer = *self
            .owner
            .get(&buffer)
            .ok_or_else(|| format!("buffer {} has no producer", buffer.0))?;
        Ok(self
            .processes
            .iter()
            .position(|p| p.layer == layer)
            .expect("owner has a process"))
    }

    /// Whether a producer supplied `buffer`.
    pub fn owns(&self, buffer: BufferId) -> bool {
        self.owner.contains_key(&buffer)
    }

    /// Has the producer of `layer` allocate and draw `buffer`.
    pub fn alloc(
        &mut self,
        layer: usize,
        buffer: BufferId,
        size: Size,
        format: PixelFormat,
        ops: &[Op],
    ) -> Result<Supplied, String> {
        self.process(layer)?;
        let index = self
            .processes
            .iter()
            .position(|p| p.layer == layer)
            .expect("started");
        let (reply, mut fds) = self.ask(
            index,
            &Message::Alloc {
                buffer: buffer.0,
                size,
                format: format.0,
                ops: ops.to_vec(),
            },
        )?;
        match reply {
            Message::Buffer {
                buffer: b,
                size,
                format,
                modifier,
                offset,
                pitch,
            } if b == buffer.0 && fds.len() == 1 => {
                self.owner.insert(buffer, layer);
                self.ledger.supplied(buffer);
                let info = BufferInfo {
                    size,
                    format: PixelFormat(format),
                    modifier: Modifier(modifier),
                };
                Record::new("supplied")
                    .field("layer", layer)
                    .field("pid", self.processes[index].child.id())
                    .field("buffer", buffer.0)
                    .field("width", size.width)
                    .field("height", size.height)
                    .field("pitch", pitch)
                    .field("modifier", format!("{modifier:#x}"))
                    .emit();
                Ok(Supplied {
                    fd: fds.remove(0),
                    offset,
                    pitch,
                    info,
                })
            }
            other => Err(format!(
                "producer {layer}: unexpected reply to alloc ({other:?}, {} fds)",
                fds.len()
            )),
        }
    }

    /// Has the producer redraw `buffer`. Call it only once the engine has
    /// accepted `begin_write` for the buffer. A buffer that was drawn but
    /// never shown since (so the engine never reported a release) is
    /// handed back to the producer first, since the display never read it.
    pub fn draw(&mut self, buffer: BufferId, ops: &[Op]) -> Result<u32, String> {
        let index = self.index_of(buffer)?;
        if self.ledger.needs_return(buffer) {
            self.released(buffer, None)?;
            self.ledger.returned();
        }
        let drawn = match self.ask(
            index,
            &Message::Draw {
                buffer: buffer.0,
                ops: ops.to_vec(),
            },
        )? {
            (Message::Drawn { buffer: b, draw_us }, _) if b == buffer.0 => draw_us,
            (other, _) => return Err(format!("unexpected reply to draw: {other:?}")),
        };
        self.ledger.drawn(buffer);
        Ok(drawn)
    }

    /// Tells the producer that `buffer` is no longer read by the display,
    /// handing it the buffer's release fence if there is one
    /// (`DrmBackend::take_release_fence`).
    pub fn released(&mut self, buffer: BufferId, fence: Option<OwnedFd>) -> Result<(), String> {
        self.pass_release(buffer, fence)
    }

    /// The engine reported `buffer` released. Whether `Released` must be
    /// sent for it now: false if `--early-release` sent it already in this
    /// display cycle (once; the next event sends again).
    pub fn release_at_event(&mut self, buffer: BufferId) -> bool {
        self.ledger.release_at_event(buffer)
    }

    /// `--early-release`, right after a commit showing `shown` returned and
    /// before its latch: every lent buffer the commit takes off screen whose
    /// release fence `take` hands out (`DrmBackend::take_release_fence`) is
    /// released to its producer now, with the fence, which is normally still
    /// unsignalled. A buffer without a fence is left for the engine's
    /// `Released` event. Does nothing without the option.
    pub fn release_early(
        &mut self,
        shown: &[BufferId],
        take: impl FnMut(BufferId) -> io::Result<Option<OwnedFd>>,
    ) -> Result<(), String> {
        if !self.early_release {
            return Ok(());
        }
        let (now, errors) = plan_early(&self.ledger, shown, take);
        for (buffer, e) in errors {
            // The fence counts as taken: the event releases it without one.
            Record::new("release_fence_error")
                .field("buffer", buffer.0)
                .field("error", e)
                .emit();
        }
        for (buffer, fence) in now {
            self.pass_release(buffer, Some(fence))?;
            self.ledger.sent_early(buffer);
        }
        Ok(())
    }

    fn pass_release(&mut self, buffer: BufferId, fence: Option<OwnedFd>) -> Result<(), String> {
        let index = self.index_of(buffer)?;
        let fenced = fence.is_some();
        match self.ask_with(
            index,
            &Message::Released { buffer: buffer.0 },
            fence.as_ref().map(|f| f.as_fd()),
        )? {
            (Message::Ack { buffer: b }, _) if b == buffer.0 => {
                self.ledger.released(buffer);
                if fenced {
                    self.ledger.release_fences_sent += 1;
                }
                Ok(())
            }
            (other, _) => Err(format!("unexpected reply to release: {other:?}")),
        }
    }

    /// Checksum of `buffer`'s visible bytes, computed by its producer.
    pub fn checksum(&mut self, buffer: BufferId) -> Result<u64, String> {
        let index = self.index_of(buffer)?;
        match self.ask(index, &Message::Checksum { buffer: buffer.0 })? {
            (Message::Sum { buffer: b, value }, _) if b == buffer.0 => Ok(value),
            (other, _) => Err(format!("unexpected reply to checksum: {other:?}")),
        }
    }

    /// Stops every producer and prints what each counted. Returns the
    /// number of refused requests (drawing into a lent buffer, double
    /// releases) and of producers that did not end cleanly.
    pub fn finish(&mut self) -> u32 {
        let mut problems = 0;
        for mut process in self.processes.drain(..) {
            let socket = process.socket.as_fd();
            let _ = send(socket, &Message::Quit, None);
            let mut record = Record::new("producer_exit")
                .field("layer", process.layer)
                .field("pid", process.child.id());
            match recv(socket) {
                Ok(Some((
                    Message::Bye {
                        allocs,
                        draws,
                        releases,
                        refused,
                    },
                    _,
                ))) => {
                    problems += refused;
                    record = record
                        .field("allocs", allocs)
                        .field("draws", draws)
                        .field("releases", releases)
                        .field("refused", refused);
                }
                other => {
                    problems += 1;
                    record = record.field("bye", format!("{other:?}"));
                }
            }
            drop(process.socket);
            match process.child.wait() {
                Ok(status) if status.success() => record = record.field("status", "ok"),
                Ok(status) => {
                    problems += 1;
                    record = record.field("status", status);
                }
                Err(e) => {
                    problems += 1;
                    record = record.field("status", e);
                }
            }
            record.emit();
        }
        summary_record(&self.ledger, problems, self.early_release).emit();
        PROBLEMS.fetch_add(problems, Ordering::Relaxed);
        problems
    }
}

impl Drop for Producers {
    fn drop(&mut self) {
        if !self.processes.is_empty() {
            self.finish();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_messages() -> Vec<Message> {
        let rect = Rect::new(-3, 4, 100, 50);
        let ops = vec![
            Op::Fill {
                rect,
                colour: 0xFF00_2080,
            },
            Op::Border {
                rect,
                thickness: 8,
                colour: 0xFFFF_FFFF,
            },
            Op::Checker {
                rect,
                cell: 64,
                a: 1,
                b: 2,
            },
        ];
        vec![
            Message::Alloc {
                buffer: 7,
                size: Size::new(1280, 800),
                format: PixelFormat::ARGB8888.0,
                ops: ops.clone(),
            },
            Message::Draw { buffer: 7, ops },
            Message::Draw {
                buffer: 8,
                ops: Vec::new(),
            },
            Message::Released { buffer: 7 },
            Message::Checksum { buffer: 7 },
            Message::Quit,
            Message::Buffer {
                buffer: 7,
                size: Size::new(640, 400),
                format: PixelFormat::XRGB8888.0,
                modifier: 0x00ff_ffff_ffff_ffff,
                offset: 0,
                pitch: 2560,
            },
            Message::Drawn {
                buffer: 7,
                draw_us: 1234,
            },
            Message::Ack { buffer: 7 },
            Message::Sum {
                buffer: 7,
                value: 0xcbf2_9ce4_8422_2325,
            },
            Message::Failed("buffer 7 is lent".into()),
            Message::Bye {
                allocs: 6,
                draws: 1194,
                releases: 1194,
                refused: 0,
            },
        ]
    }

    #[test]
    fn every_message_survives_encoding() {
        for message in all_messages() {
            let bytes = message.encode().unwrap();
            assert_eq!(Message::decode(&bytes).unwrap(), message, "{bytes:02x?}");
        }
    }

    #[test]
    fn encoding_is_little_endian_and_fixed() {
        assert_eq!(
            Message::Released {
                buffer: 0x0102_0304
            }
            .encode()
            .unwrap(),
            [0x03, 0x04, 0x03, 0x02, 0x01]
        );
        assert_eq!(Message::Quit.encode().unwrap(), [0x05]);
        let fill = Message::Draw {
            buffer: 1,
            ops: vec![Op::Fill {
                rect: Rect::new(1, 2, 3, 4),
                colour: 0xAABB_CCDD,
            }],
        };
        assert_eq!(
            fill.encode().unwrap(),
            [
                0x02, 1, 0, 0, 0, // Draw, buffer 1
                1, 0, // one step
                1, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0, // fill, rect
                0xDD, 0xCC, 0xBB, 0xAA, // colour
            ]
        );
    }

    #[test]
    fn truncated_or_padded_messages_are_refused() {
        for message in all_messages() {
            let bytes = message.encode().unwrap();
            if !matches!(message, Message::Failed(_)) {
                for cut in 0..bytes.len() {
                    assert!(
                        Message::decode(&bytes[..cut]).is_err(),
                        "{message:?} cut at {cut}"
                    );
                }
                let mut padded = bytes.clone();
                padded.push(0);
                assert!(Message::decode(&padded).is_err(), "{message:?} padded");
            }
        }
        assert!(Message::decode(&[0x42]).is_err());
        // Unknown drawing step.
        assert!(Message::decode(&[0x02, 1, 0, 0, 0, 1, 0, 9]).is_err());
    }

    #[test]
    fn too_many_steps_are_refused() {
        let ops = vec![
            Op::Fill {
                rect: Rect::new(0, 0, 1, 1),
                colour: 0
            };
            MAX_OPS + 1
        ];
        assert!(Message::Draw { buffer: 1, ops }.encode().is_err());
        let mut bytes = vec![0x02, 1, 0, 0, 0];
        bytes.extend_from_slice(&((MAX_OPS + 1) as u16).to_le_bytes());
        assert!(Message::decode(&bytes).is_err());
    }

    #[test]
    fn a_buffer_reply_carries_its_descriptor_over_a_socket() {
        let (harness, producer) = wire::seqpacket_pair().unwrap();
        let file = std::fs::File::open("/dev/null").unwrap();
        let reply = Message::Buffer {
            buffer: 3,
            size: Size::new(16, 16),
            format: PixelFormat::XRGB8888.0,
            modifier: 0,
            offset: 0,
            pitch: 64,
        };
        send(producer.as_fd(), &reply, Some(file.as_fd())).unwrap();
        let (got, fds) = recv(harness.as_fd()).unwrap().unwrap();
        assert_eq!(got, reply);
        assert_eq!(fds.len(), 1);
        drop(producer);
        assert!(recv(harness.as_fd()).unwrap().is_none());
    }

    /// `Released` carries the release fence as `SCM_RIGHTS`, and the
    /// producer's wait sees it signal. A socket stands in for the
    /// `sync_file` (readable = signalled); host only, no kernel fence.
    #[test]
    fn a_release_carries_its_fence_and_the_wait_sees_it_signal() {
        let (harness, producer) = wire::seqpacket_pair().unwrap();
        let (fence, signal) = std::os::unix::net::UnixStream::pair().unwrap();
        let fence = OwnedFd::from(fence);
        let released = Message::Released { buffer: 5 };
        send(harness.as_fd(), &released, Some(fence.as_fd())).unwrap();
        drop(fence);
        let (got, mut fds) = recv(producer.as_fd()).unwrap().unwrap();
        assert_eq!(got, released);
        assert_eq!(fds.len(), 1);
        let received = fds.remove(0);
        assert!(!wait_readable(received.as_fd(), Duration::ZERO).unwrap());
        assert!(!wait_readable(received.as_fd(), Duration::from_millis(20)).unwrap());
        use std::io::Write;
        (&signal).write_all(b"s").unwrap();
        assert!(wait_readable(received.as_fd(), Duration::from_secs(1)).unwrap());
        // Without a fence the message travels as before.
        send(harness.as_fd(), &released, None).unwrap();
        let (_, fds) = recv(producer.as_fd()).unwrap().unwrap();
        assert!(fds.is_empty());
    }

    #[test]
    fn producer_side_never_releases_twice_or_draws_lent() {
        let mut l = Lending::default();
        assert!(l.add(1));
        assert!(!l.add(1));
        assert_eq!(l.check_drawable(1), Err(LendError::Lent));
        assert_eq!(l.release(1), Ok(()));
        assert_eq!(l.release(1), Err(LendError::NotLent));
        assert_eq!(l.release(9), Err(LendError::Unknown));
        assert_eq!(l.check_drawable(9), Err(LendError::Unknown));
        assert_eq!(l.check_drawable(1), Ok(()));
        l.lend(1);
        assert_eq!(l.lent_count(), 1);
    }

    /// Commits, a stop, a revoke and a device loss: every lend event
    /// (supply or draw) is a release or still lent; none is released twice.
    #[test]
    fn lends_equal_releases_plus_still_lent() {
        let mut p = Lending::default();
        let mut h = Ledger::default();
        let mut lends = 0u32;
        let ids: Vec<u32> = (0..4).collect();
        for &b in &ids {
            assert!(p.add(b));
            h.supplied(BufferId(b));
            lends += 1;
        }
        let mut sent = 0;
        let mut release = |p: &mut Lending, h: &mut Ledger, b: u32| {
            if p.release(b).is_ok() {
                h.released(BufferId(b));
                sent += 1;
            }
        };
        // N commits: the engine releases the buffers it replaced.
        release(&mut p, &mut h, 0);
        release(&mut p, &mut h, 1);
        // A duplicate release (as after a revoke) is refused, not counted.
        release(&mut p, &mut h, 1);
        // Redraw a released buffer, and one that was never shown.
        assert_eq!(p.check_drawable(0), Ok(()));
        p.lend(0);
        h.drawn(BufferId(0));
        lends += 1;
        assert!(h.needs_return(BufferId(2)));
        release(&mut p, &mut h, 2);
        h.returned();
        p.lend(2);
        h.drawn(BufferId(2));
        lends += 1;
        // Stop / revoke / device loss release the rest once each.
        for &b in &ids {
            release(&mut p, &mut h, b);
        }
        let h_lent = h.lent.len() as u32;
        assert_eq!(h.releases_sent, sent);
        assert_eq!(lends, h.releases_sent + h_lent);
        assert_eq!(h_lent as usize, p.lent_count());
        assert_eq!(h_lent, 0);
        assert_eq!(h.returned_unshown, 1);
    }

    /// A device loss that releases nothing leaves the buffers reported as
    /// lent, so released + still-lent still equals the lends.
    #[test]
    fn unreleased_buffers_stay_counted() {
        let mut p = Lending::default();
        let mut h = Ledger::default();
        for b in 0..3 {
            p.add(b);
            h.supplied(BufferId(b));
        }
        p.release(0).unwrap();
        h.released(BufferId(0));
        assert_eq!(3, h.releases_sent + h.lent.len() as u32);
        assert_eq!(p.lent_count(), h.lent.len());
    }

    /// A socket pair: the first end stands in for a `sync_file` (readable =
    /// signalled), writing to the second end signals it.
    fn fake_fence() -> (OwnedFd, std::os::unix::net::UnixStream) {
        let (fence, signal) = std::os::unix::net::UnixStream::pair().unwrap();
        (OwnedFd::from(fence), signal)
    }

    fn signal(end: &std::os::unix::net::UnixStream) {
        use std::io::Write;
        let mut end = end;
        end.write_all(b"s").unwrap();
    }

    /// Rotating three buffers with `--early-release`: each commit releases
    /// the buffer it takes off screen at once, with its fence; the engine's
    /// later `Released` event for it sends nothing more. Exactly one release
    /// per buffer per display cycle, and lends = releases + still lent.
    #[test]
    fn early_release_ledger_sends_one_release_per_buffer_per_cycle() {
        let mut p = Lending::default();
        let mut h = Ledger::default();
        let ids: Vec<BufferId> = (1..=3).map(BufferId).collect();
        let mut lends = 0u32;
        for b in &ids {
            assert!(p.add(b.0));
            h.supplied(*b);
            lends += 1;
        }
        // Buffers whose commit gave them a release fence (what
        // `take_release_fence` would hand out), with their signalling ends.
        let mut fences: HashMap<BufferId, OwnedFd> = HashMap::new();
        let mut keep = Vec::new();
        let mut on_screen: Option<BufferId> = None;
        let mut early_sent = 0u32;
        let mut event_sent = 0u32;
        let mut per_buffer: HashMap<BufferId, u32> = HashMap::new();
        for n in 0..30usize {
            let b = ids[n % 3];
            if n >= 3 {
                // Redraw, as rotate does once the engine released it.
                assert_eq!(p.check_drawable(b.0), Ok(()), "frame {n}");
                assert!(!h.needs_return(b));
                p.lend(b.0);
                h.drawn(b);
                lends += 1;
                per_buffer.insert(b, 0);
            }
            // Commit frame n: the buffer on screen leaves and gets a fence.
            if let Some(old) = on_screen.replace(b) {
                let (fence, end) = fake_fence();
                fences.insert(old, fence);
                keep.push(end);
            }
            let (now, errors) = plan_early(&h, &[b], |x| Ok(fences.remove(&x)));
            assert!(errors.is_empty());
            assert!(now.len() <= 1, "frame {n}: {now:?}");
            for (x, fence) in now {
                p.release(x.0).unwrap();
                drop(fence);
                h.released(x);
                h.sent_early(x);
                early_sent += 1;
                *per_buffer.entry(x).or_default() += 1;
            }
            // The latch: the engine reports the old buffer released.
            if n >= 1 {
                let old = ids[(n - 1) % 3];
                if h.release_at_event(old) {
                    p.release(old.0).unwrap();
                    h.released(old);
                    event_sent += 1;
                    *per_buffer.entry(old).or_default() += 1;
                }
                assert_eq!(per_buffer[&old], 1, "frame {n}: buffer {}", old.0);
            }
        }
        // Frame 0's commit takes nothing off screen; frames 1..30 one each.
        // The never-shown buffers 2 and 3 got no fence: nothing early.
        assert_eq!(early_sent, 29);
        assert_eq!(event_sent, 0);
        assert_eq!(h.early_releases, 29);
        assert_eq!(h.releases_sent, 29);
        assert!(h.early.is_empty());
        let still_lent = h.lent.len() as u32;
        assert_eq!(lends, h.releases_sent + still_lent);
        assert_eq!(p.lent_count(), h.lent.len());
    }

    /// No fence early (`Ok(None)`: no `OUT_FENCE_PTR`, nothing assigned) or
    /// a failed take: nothing is released before the latch, and the
    /// engine's event releases the buffer, once, as without the option.
    #[test]
    fn early_release_falls_back_to_the_event_without_a_fence() {
        let mut h = Ledger::default();
        for b in 1..=3 {
            h.supplied(BufferId(b));
        }
        let mut asked = Vec::new();
        let (now, errors) = plan_early(&h, &[BufferId(2)], |b| {
            asked.push(b);
            Ok(None)
        });
        assert_eq!(asked, [BufferId(1), BufferId(3)]);
        assert!(now.is_empty() && errors.is_empty());
        let (now, errors) = plan_early(&h, &[BufferId(2)], |_| Err(io::Error::other("EMFILE")));
        assert!(now.is_empty());
        assert_eq!(errors.len(), 2);
        // The event path sends the release.
        assert!(h.release_at_event(BufferId(1)));
        h.released(BufferId(1));
        assert!(h.release_at_event(BufferId(1)));
        assert_eq!(h.early_releases, 0);
        assert_eq!(h.releases_sent, 1);
        // An early release is skipped at its event once, not for ever.
        h.drawn(BufferId(1));
        h.released(BufferId(1));
        h.sent_early(BufferId(1));
        assert!(!h.release_at_event(BufferId(1)));
        assert!(h.release_at_event(BufferId(1)));
        // A redraw forgets an early release still waiting for its event.
        h.sent_early(BufferId(3));
        h.drawn(BufferId(3));
        assert!(h.release_at_event(BufferId(3)));
    }

    fn test_producer(early_release: bool) -> Producer {
        let null = std::fs::File::open("/dev/null").unwrap();
        Producer {
            card: Card::from_fd(OwnedFd::from(null)),
            buffers: HashMap::new(),
            lending: Lending::default(),
            counters: Counters::default(),
            release_fences: HashMap::new(),
            early_release,
        }
    }

    /// With `--early-release` a producer receives a fence that has not
    /// signalled yet (`signalled_on_receipt=no`), then really waits on it
    /// (`was_pending=yes`, a `wait_us` covering the time until it signals).
    /// The fence travels as `SCM_RIGHTS`, as from the harness.
    #[test]
    fn early_release_producer_waits_on_a_pending_fence() {
        let (harness, theirs) = wire::seqpacket_pair().unwrap();
        let (fence, end) = fake_fence();
        send(
            harness.as_fd(),
            &Message::Released { buffer: 5 },
            Some(fence.as_fd()),
        )
        .unwrap();
        drop(fence);
        let (message, fds) = recv(theirs.as_fd()).unwrap().unwrap();
        assert_eq!(message, Message::Released { buffer: 5 });
        let mut producer = test_producer(true);
        assert!(producer.lending.add(5));
        let (reply, record) = producer.note_release(5, fds.into_iter().next()).unwrap();
        assert_eq!(reply, Message::Ack { buffer: 5 });
        assert_eq!(
            record.unwrap().to_string(),
            "release_fence buffer=5 signalled_on_receipt=no"
        );
        let signaller = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            signal(&end);
            end
        });
        let record = producer.settle_release_fence(5).unwrap().unwrap();
        let _end = signaller.join().unwrap();
        let line = record.to_string();
        assert!(
            line.starts_with("release_fence_wait buffer=5 signalled=yes wait_us="),
            "{line}"
        );
        assert!(line.ends_with(" was_pending=yes"), "{line}");
        let wait_us: u64 = line
            .split(" wait_us=")
            .nth(1)
            .and_then(|v| v.split(' ').next())
            .unwrap()
            .parse()
            .unwrap();
        assert!(wait_us >= 20_000, "{line}");
        // Used up: the next draw does not wait again; nothing refused.
        assert!(producer.release_fences.is_empty());
        assert_eq!(producer.counters.refused, 0);
        assert_eq!(producer.counters.releases, 1);
    }

    /// A fence that signalled before the wait: `was_pending=no`.
    #[test]
    fn early_release_wait_on_a_signalled_fence_was_not_pending() {
        let (fence, end) = fake_fence();
        signal(&end);
        let wait = FenceWait::wait(fence.as_fd(), Duration::from_secs(1)).unwrap();
        assert!(!wait.was_pending && wait.signalled);
        let (fence, _end) = fake_fence();
        let wait = FenceWait::wait(fence.as_fd(), Duration::from_millis(10)).unwrap();
        assert!(wait.was_pending && !wait.signalled);
        assert!(wait
            .record(3)
            .to_string()
            .starts_with("release_fence_wait buffer=3 signalled=no wait_us="));
    }

    /// Without the option nothing changes: the producer does not wait at
    /// the release (the fence stays for the next draw), the harness sends
    /// nothing early, and the records keep their fields, the new ones last.
    #[test]
    fn early_release_off_keeps_the_default_behaviour() {
        let mut producer = test_producer(false);
        producer.lending.add(5);
        let (fence, _end) = fake_fence();
        producer.note_release(5, Some(fence)).unwrap();
        assert!(producer.settle_release_fence(5).unwrap().is_none());
        assert!(producer.release_fences.contains_key(&5));

        let mut producers = Producers::new(PathBuf::from("/nonexistent"));
        producers.ledger.supplied(BufferId(1));
        let mut asked = false;
        producers
            .release_early(&[], |_| {
                asked = true;
                Ok(None)
            })
            .unwrap();
        assert!(!asked);
        assert!(producers.release_at_event(BufferId(1)));

        let mut h = Ledger {
            releases_sent: 1194,
            release_fences_sent: 1194,
            ..Ledger::default()
        };
        assert_eq!(
            summary_record(&h, 0, false).to_string(),
            "producers releases_passed_on=1194 release_fences_passed_on=1194 \
             returned_unshown=0 problems=0 early_releases=0 early_release=off"
        );
        h.early_releases = 1194;
        assert!(summary_record(&h, 0, true)
            .to_string()
            .ends_with(" early_releases=1194 early_release=on"));
    }
}
