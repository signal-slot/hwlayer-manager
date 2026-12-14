//! CPU encoder for Arm AFBC buffers of 32 bpp formats, used by the
//! `afbc_probe` example.
//!
//! The layout is the one written down in `docs/afbc-layout-source-2026-12-14.md`
//! (read from source: Linux v6.18.55 `drm_fourcc.h`,
//! `drm_gem_framebuffer_helper.c` and `rockchip_drm_vop2.c`, Mesa 26.3.2
//! `src/panfrost/lib/pan_afbc.h`; the points no open source states are tagged
//! inferred there and in the comments below).
//!
//! Every superblock is written with **uncompressed subblocks** only: each
//! 4x4 subblock is 64 bytes of the 16 pixels as linear little-endian 32-bit
//! values, and its 6-bit size field in the header is 1 (the "uncompressed"
//! code). Nothing is compressed, so no copy block is ever used and the
//! copy-block restriction (CBR) holds trivially.
//!
//! The buffer is:
//!
//! ```text
//! offset 0                 header: one 16-byte header block per superblock,
//!                          superblocks in raster order, rows of
//!                          ceil(width / superblock width) blocks
//! body_offset (128-aligned) body: superblock n's payload at
//!                          body_offset + n * 1024 (the SPARSE position; the
//!                          packed layout puts them in the same place because
//!                          every payload has the same size)
//! ```
//!
//! Nothing here touches a device.

// The DRM modes of the probe come in a later change; until then the binary
// uses only part of the module, and the host tests use the rest.
#![allow(dead_code)]

use std::fmt;

/// `DRM_FORMAT_MOD_VENDOR_ARM` (0x08) in bits 63..56 and
/// `DRM_FORMAT_MOD_ARM_TYPE_AFBC` (0) in bits 55..52 (drm_fourcc.h).
pub const ARM_AFBC_PREFIX: u64 = 0x08 << 56;
/// Bits 63..52 of a modifier: vendor and Arm modifier type.
pub const VENDOR_AND_TYPE_MASK: u64 = 0xfff << 52;

/// `AFBC_FORMAT_MOD_BLOCK_SIZE_MASK`.
pub const BLOCK_SIZE_MASK: u64 = 0xf;
/// `AFBC_FORMAT_MOD_BLOCK_SIZE_16x16`.
pub const BLOCK_SIZE_16X16: u64 = 1;
/// `AFBC_FORMAT_MOD_BLOCK_SIZE_32x8`.
pub const BLOCK_SIZE_32X8: u64 = 2;
/// `AFBC_FORMAT_MOD_BLOCK_SIZE_64x4`.
pub const BLOCK_SIZE_64X4: u64 = 3;
/// `AFBC_FORMAT_MOD_BLOCK_SIZE_32x8_64x4`.
pub const BLOCK_SIZE_32X8_64X4: u64 = 4;
/// `AFBC_FORMAT_MOD_YTR`.
pub const YTR: u64 = 1 << 4;
/// `AFBC_FORMAT_MOD_SPLIT`.
pub const SPLIT: u64 = 1 << 5;
/// `AFBC_FORMAT_MOD_SPARSE`.
pub const SPARSE: u64 = 1 << 6;
/// `AFBC_FORMAT_MOD_CBR`.
pub const CBR: u64 = 1 << 7;
/// `AFBC_FORMAT_MOD_TILED`.
pub const TILED: u64 = 1 << 8;
/// `AFBC_FORMAT_MOD_SC`.
pub const SC: u64 = 1 << 9;
/// `AFBC_FORMAT_MOD_DB`.
pub const DB: u64 = 1 << 10;
/// `AFBC_FORMAT_MOD_BCH`.
pub const BCH: u64 = 1 << 11;
/// `AFBC_FORMAT_MOD_USM`.
pub const USM: u64 = 1 << 12;

/// Flags the encoder refuses, with their drm_fourcc.h names.
const REFUSED_FLAGS: [(u64, &str); 6] = [
    (SPLIT, "SPLIT"),
    (TILED, "TILED"),
    (SC, "SC"),
    (DB, "DB"),
    (BCH, "BCH"),
    (USM, "USM"),
];
/// Every AFBC mode bit drm_fourcc.h v6.18.55 defines.
const KNOWN_BITS: u64 = BLOCK_SIZE_MASK | YTR | SPLIT | SPARSE | CBR | TILED | SC | DB | BCH | USM;

/// Header block size in bytes (`AFBC_HEADER_SIZE`, drm_gem_framebuffer_helper.c).
pub const HEADER_BLOCK_BYTES: u64 = 16;
/// Header size alignment the kernel uses for the minimum buffer size
/// (`AFBC_HDR_ALIGN`).
pub const KERNEL_HDR_ALIGN: u64 = 64;
/// Body start alignment this encoder uses: 128, the Mesa value for Mali
/// arch >= 6 (`pan_afbc_body_align`), which also meets the kernel's 64.
pub const BODY_ALIGN: u64 = 128;
/// Superblock payload alignment (`AFBC_SUPERBLOCK_ALIGNMENT`, and the
/// SPARSE rule "rounding up to the next multiple of 128 bytes").
pub const SUPERBLOCK_ALIGN: u64 = 128;
/// Pixels per superblock (`AFBC_SUPERBLOCK_PIXELS`): 16x16 and 32x8 alike.
pub const SUPERBLOCK_PIXELS: u64 = 256;
/// Bytes per pixel of the formats the encoder takes.
pub const CPP: u64 = 4;
/// Bytes of one uncompressed 4x4 subblock of a 32 bpp format.
pub const SUBBLOCK_BYTES: usize = 4 * 4 * CPP as usize;
/// Header size code of an uncompressed subblock (Mesa
/// `pan_afbc_payload_size`: a size of 1 stands for the uncompressed size).
pub const UNCOMPRESSED_SUBBLOCK: u8 = 1;
/// The kernel's frame buffer limit on Rockchip (`max_width`/`max_height`
/// 4096 in rockchip_drm_fb.c); also keeps every offset in a `u32`.
pub const MAX_DIMENSION: u32 = 4096;

/// Superblock size of a modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockSize {
    /// `AFBC_FORMAT_MOD_BLOCK_SIZE_16x16`.
    B16x16,
    /// `AFBC_FORMAT_MOD_BLOCK_SIZE_32x8`.
    B32x8,
}

impl BlockSize {
    /// Superblock width in pixels.
    pub fn width(self) -> u32 {
        match self {
            BlockSize::B16x16 => 16,
            BlockSize::B32x8 => 32,
        }
    }

    /// Superblock height in pixels.
    pub fn height(self) -> u32 {
        match self {
            BlockSize::B16x16 => 16,
            BlockSize::B32x8 => 8,
        }
    }

    /// The modifier's block size bits.
    pub fn bits(self) -> u64 {
        match self {
            BlockSize::B16x16 => BLOCK_SIZE_16X16,
            BlockSize::B32x8 => BLOCK_SIZE_32X8,
        }
    }

    /// Subblock positions, in units of 4x4 subblocks, in the order the
    /// payload stores them. **Inferred**: no source read for the page states
    /// the order (see the page, section "Subblock order"). The 16x16 table
    /// is the one recalled from Arm's AFBC description; the 32x8 table is a
    /// guess (column pairs left to right, top then bottom). The
    /// `SubblockIndex` content shows the real order on a screen.
    pub fn default_order(self) -> SubblockOrder {
        match self {
            BlockSize::B16x16 => SubblockOrder(ORDER_16X16),
            BlockSize::B32x8 => SubblockOrder(ORDER_32X8),
        }
    }
}

/// (x, y) of payload subblock i inside a 16x16 superblock:
///
/// ```text
///  2  1 14 13
///  3  0 15 12
///  4  7  8 11
///  5  6  9 10
/// ```
const ORDER_16X16: [(u8, u8); 16] = [
    (1, 1),
    (1, 0),
    (0, 0),
    (0, 1),
    (0, 2),
    (0, 3),
    (1, 3),
    (1, 2),
    (2, 2),
    (2, 3),
    (3, 3),
    (3, 2),
    (3, 1),
    (3, 0),
    (2, 0),
    (2, 1),
];

/// (x, y) of payload subblock i inside a 32x8 superblock (inferred guess):
///
/// ```text
///  0  2  4  6  8 10 12 14
///  1  3  5  7  9 11 13 15
/// ```
const ORDER_32X8: [(u8, u8); 16] = [
    (0, 0),
    (0, 1),
    (1, 0),
    (1, 1),
    (2, 0),
    (2, 1),
    (3, 0),
    (3, 1),
    (4, 0),
    (4, 1),
    (5, 0),
    (5, 1),
    (6, 0),
    (6, 1),
    (7, 0),
    (7, 1),
];

/// Positions (in subblock units) of the 16 payload subblocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubblockOrder(pub [(u8, u8); 16]);

impl SubblockOrder {
    /// Checks that the table is a permutation of the superblock's 16
    /// subblock positions.
    pub fn validate(&self, block: BlockSize) -> Result<(), String> {
        let cols = block.width() / 4;
        let rows = block.height() / 4;
        let mut seen = [false; 16];
        for &(x, y) in &self.0 {
            if u32::from(x) >= cols || u32::from(y) >= rows {
                return Err(format!(
                    "subblock ({x},{y}) outside a {}x{} superblock",
                    block.width(),
                    block.height()
                ));
            }
            let slot = (u32::from(y) * cols + u32::from(x)) as usize;
            if seen[slot] {
                return Err(format!("subblock ({x},{y}) listed twice"));
            }
            seen[slot] = true;
        }
        Ok(())
    }
}

/// A modifier the encoder can build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AfbcModifier {
    /// The modifier value as given.
    pub raw: u64,
    /// Superblock size.
    pub block: BlockSize,
    /// `AFBC_FORMAT_MOD_SPARSE`.
    pub sparse: bool,
    /// `AFBC_FORMAT_MOD_YTR`. Uncompressed subblocks carry the pixels
    /// untransformed (inferred, see the page), so YTR does not change the
    /// bytes this encoder writes.
    pub ytr: bool,
    /// `AFBC_FORMAT_MOD_CBR`: met trivially, no copy blocks are written.
    pub cbr: bool,
}

/// Why a modifier cannot be encoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModifierError {
    /// Bits 63..52 are not Arm / AFBC (linear, Rockchip RFBC or tiled,
    /// another vendor, Arm AFRC or MISC).
    NotArmAfbc(u64),
    /// A block size other than 16x16 and 32x8.
    BlockSize(u64),
    /// Known AFBC flags the encoder does not implement.
    Unsupported(u64, Vec<&'static str>),
    /// Mode bits drm_fourcc.h does not define.
    UnknownBits(u64, u64),
}

impl fmt::Display for ModifierError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModifierError::NotArmAfbc(m) => {
                write!(f, "modifier {m:#018x} is not an Arm AFBC modifier")
            }
            ModifierError::BlockSize(m) => write!(
                f,
                "modifier {m:#018x}: block size {} not encoded (only 16x16 and 32x8)",
                m & BLOCK_SIZE_MASK
            ),
            ModifierError::Unsupported(m, names) => write!(
                f,
                "modifier {m:#018x}: flags {} not encoded",
                names.join("|")
            ),
            ModifierError::UnknownBits(m, bits) => {
                write!(f, "modifier {m:#018x}: unknown AFBC bits {bits:#x}")
            }
        }
    }
}

/// Builds an Arm AFBC modifier value from block size and flags.
pub fn modifier(block: BlockSize, flags: u64) -> u64 {
    ARM_AFBC_PREFIX | block.bits() | flags
}

/// Accepts exactly the modifiers the encoder can build: Arm AFBC, block
/// size 16x16 or 32x8, any of YTR, SPARSE and CBR, nothing else.
pub fn parse_modifier(raw: u64) -> Result<AfbcModifier, ModifierError> {
    if raw & VENDOR_AND_TYPE_MASK != ARM_AFBC_PREFIX {
        return Err(ModifierError::NotArmAfbc(raw));
    }
    let mode = raw & !VENDOR_AND_TYPE_MASK;
    let unknown = mode & !KNOWN_BITS;
    if unknown != 0 {
        return Err(ModifierError::UnknownBits(raw, unknown));
    }
    let block = match mode & BLOCK_SIZE_MASK {
        BLOCK_SIZE_16X16 => BlockSize::B16x16,
        BLOCK_SIZE_32X8 => BlockSize::B32x8,
        _ => return Err(ModifierError::BlockSize(raw)),
    };
    let refused: Vec<&'static str> = REFUSED_FLAGS
        .iter()
        .filter(|(bit, _)| mode & bit != 0)
        .map(|&(_, name)| name)
        .collect();
    if !refused.is_empty() {
        return Err(ModifierError::Unsupported(raw, refused));
    }
    Ok(AfbcModifier {
        raw,
        block,
        sparse: mode & SPARSE != 0,
        ytr: mode & YTR != 0,
        cbr: mode & CBR != 0,
    })
}

/// The 32 bpp formats the encoder takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// `DRM_FORMAT_XRGB8888`.
    Xr24,
    /// `DRM_FORMAT_ARGB8888`.
    Ar24,
    /// `DRM_FORMAT_XBGR8888`.
    Xb24,
    /// `DRM_FORMAT_ABGR8888`.
    Ab24,
}

impl Format {
    /// Parses the fourcc name (`XR24`, `AR24`, `XB24`, `AB24`).
    pub fn from_name(name: &str) -> Option<Format> {
        match name {
            "XR24" => Some(Format::Xr24),
            "AR24" => Some(Format::Ar24),
            "XB24" => Some(Format::Xb24),
            "AB24" => Some(Format::Ab24),
            _ => None,
        }
    }

    /// The fourcc name.
    pub fn name(self) -> &'static str {
        match self {
            Format::Xr24 => "XR24",
            Format::Ar24 => "AR24",
            Format::Xb24 => "XB24",
            Format::Ab24 => "AB24",
        }
    }

    /// The fourcc code as a little-endian `u32`.
    pub fn fourcc(self) -> u32 {
        u32::from_le_bytes(*self.name().as_bytes().first_chunk().unwrap_or(&[0; 4]))
    }

    /// The pixel's value in the linear format, as the `u32` whose
    /// little-endian bytes are stored (X set to 0xff).
    pub fn pack(self, rgba: Rgba) -> u32 {
        let Rgba(r, g, b, a) = rgba;
        let (r, g, b, a) = (u32::from(r), u32::from(g), u32::from(b), u32::from(a));
        match self {
            Format::Xr24 => 0xff00_0000 | r << 16 | g << 8 | b,
            Format::Ar24 => a << 24 | r << 16 | g << 8 | b,
            Format::Xb24 => 0xff00_0000 | b << 16 | g << 8 | r,
            Format::Ab24 => a << 24 | b << 16 | g << 8 | r,
        }
    }
}

/// An 8-bit RGBA colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

/// Buffer geometry, and what to give ADDFB2 and the dumb buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Picture width (ADDFB2 `width`).
    pub width: u32,
    /// Picture height (ADDFB2 `height`).
    pub height: u32,
    /// The modifier.
    pub modifier: AfbcModifier,
    /// Superblocks per row.
    pub sb_cols: u32,
    /// Superblock rows.
    pub sb_rows: u32,
    /// Width padded to the superblock width.
    pub aligned_width: u32,
    /// Height padded to the superblock height.
    pub aligned_height: u32,
    /// ADDFB2 `pitches[0]`: `aligned_width * 4`. The VOP2 derives the header
    /// row stride from it (`stride = pitch * 8 / bpp`, then
    /// `ALIGN(stride, block_w) / block_w * 16`), so it must not be larger.
    pub pitch: u32,
    /// ADDFB2 `offsets[0]`: always 0 (the VOP2 points `AFBC_HDR_PTR` at the
    /// frame buffer's offset 0 plus `offsets[0]`, and the header offsets
    /// count from the first header block).
    pub offset: u32,
    /// Bytes of header blocks (`sb_cols * sb_rows * 16`).
    pub header_bytes: u32,
    /// Start of the body, `header_bytes` rounded up to 128.
    pub body_offset: u32,
    /// Bytes reserved per superblock payload (1024 for 32 bpp).
    pub payload_stride: u32,
    /// Buffer size this encoder writes.
    pub size: u32,
    /// The minimum size `drm_gem_fb_afbc_init` checks
    /// (`ALIGN(n * 16, 64) + n * ALIGN(bpp * 256 / 8, 128)`).
    pub kernel_min_size: u32,
}

/// Why a layout cannot be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// Width or height 0 or above [`MAX_DIMENSION`].
    Dimension(u32, u32),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::Dimension(w, h) => write!(
                f,
                "size {w}x{h} out of range (1..={MAX_DIMENSION} each way)"
            ),
        }
    }
}

fn align(v: u64, a: u64) -> u64 {
    v.div_ceil(a) * a
}

impl Layout {
    /// Computes the layout of a `width` x `height` buffer.
    pub fn new(width: u32, height: u32, modifier: AfbcModifier) -> Result<Layout, LayoutError> {
        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
            return Err(LayoutError::Dimension(width, height));
        }
        let bw = modifier.block.width();
        let bh = modifier.block.height();
        let sb_cols = width.div_ceil(bw);
        let sb_rows = height.div_ceil(bh);
        let n = u64::from(sb_cols) * u64::from(sb_rows);
        let header_bytes = n * HEADER_BLOCK_BYTES;
        let body_offset = align(header_bytes, BODY_ALIGN);
        let payload_stride = align(SUPERBLOCK_PIXELS * CPP, SUPERBLOCK_ALIGN);
        let size = body_offset + n * payload_stride;
        let kernel_min_size = align(header_bytes, KERNEL_HDR_ALIGN) + n * payload_stride;
        // 4096x4096 at 32 bpp is 64 MiB plus 1 MiB of header: fits in u32.
        let to_u32 = |v: u64| u32::try_from(v).unwrap_or(u32::MAX);
        Ok(Layout {
            width,
            height,
            modifier,
            sb_cols,
            sb_rows,
            aligned_width: sb_cols * bw,
            aligned_height: sb_rows * bh,
            pitch: sb_cols * bw * CPP as u32,
            offset: 0,
            header_bytes: to_u32(header_bytes),
            body_offset: to_u32(body_offset),
            payload_stride: to_u32(payload_stride),
            size: to_u32(size),
            kernel_min_size: to_u32(kernel_min_size),
        })
    }

    /// Number of superblocks.
    pub fn superblocks(&self) -> u32 {
        self.sb_cols * self.sb_rows
    }

    /// Byte offset of superblock `index`'s header block.
    pub fn header_offset(&self, index: u32) -> u32 {
        index * HEADER_BLOCK_BYTES as u32
    }

    /// Byte offset (from the buffer start) of superblock `index`'s payload.
    pub fn payload_offset(&self, index: u32) -> u32 {
        self.body_offset + index * self.payload_stride
    }

    /// Height of a dumb buffer of `pitch / 4` 32 bpp pixels per row that
    /// holds `size` bytes.
    pub fn dumb_height(&self) -> u32 {
        self.size.div_ceil(self.pitch)
    }

    /// The `LAYOUT` line the probe prints.
    pub fn describe(&self) -> String {
        format!(
            "LAYOUT width={} height={} modifier={:#018x} block={}x{} sparse={} ytr={} cbr={} \
             superblocks={}x{} aligned={}x{} pitch={} offset={} header_bytes={} body_offset={} \
             payload_stride={} size={} kernel_min_size={} dumb={}x{}",
            self.width,
            self.height,
            self.modifier.raw,
            self.modifier.block.width(),
            self.modifier.block.height(),
            self.modifier.sparse,
            self.modifier.ytr,
            self.modifier.cbr,
            self.sb_cols,
            self.sb_rows,
            self.aligned_width,
            self.aligned_height,
            self.pitch,
            self.offset,
            self.header_bytes,
            self.body_offset,
            self.payload_stride,
            self.size,
            self.kernel_min_size,
            self.pitch / CPP as u32,
            self.dumb_height()
        )
    }
}

/// One 16-byte header block: bytes 0..4 the payload offset from the start
/// of the buffer (little-endian), then the sixteen 6-bit subblock sizes,
/// size i in bits `32 + 6 i .. 38 + 6 i` of the block read as a
/// little-endian 128-bit value (Mesa `pan_afbc_header_subblock_size`).
pub fn header_block(payload_offset: u32, sizes: &[u8; 16]) -> [u8; 16] {
    let mut v = u128::from(payload_offset);
    for (i, &s) in sizes.iter().enumerate() {
        v |= u128::from(s & 0x3f) << (32 + 6 * i);
    }
    v.to_le_bytes()
}

/// The payload offset and the 16 sizes of a header block (the inverse of
/// [`header_block`]).
pub fn parse_header_block(block: &[u8; 16]) -> (u32, [u8; 16]) {
    let v = u128::from_le_bytes(*block);
    let mut sizes = [0u8; 16];
    for (i, s) in sizes.iter_mut().enumerate() {
        *s = ((v >> (32 + 6 * i)) & 0x3f) as u8;
    }
    (v as u32, sizes)
}

/// What the payload subblocks hold.
#[derive(Clone, Copy)]
pub enum Content<'a> {
    /// The picture: `pixel(x, y)` gives the linear-format value (see
    /// [`Format::pack`]) of each pixel inside the picture; padding pixels
    /// repeat the nearest edge pixel.
    Picture(&'a dyn Fn(u32, u32) -> u32),
    /// Diagnostic: payload subblock i of every superblock is filled with
    /// `colours[i]`, whatever its position. On a screen the picture then
    /// shows where the decoder places each payload subblock, i.e. the real
    /// subblock order.
    SubblockIndex(&'a [u32; 16]),
}

/// Why encoding failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EncodeError {
    /// The buffer is smaller than [`Layout::size`].
    BufferTooSmall(usize, u32),
    /// The order table is not a permutation of the superblock's subblocks.
    BadOrder(String),
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncodeError::BufferTooSmall(have, need) => {
                write!(f, "buffer of {have} bytes, the layout needs {need}")
            }
            EncodeError::BadOrder(why) => write!(f, "bad subblock order: {why}"),
        }
    }
}

/// Writes the AFBC buffer into `buf` (header, zero padding up to the body,
/// payloads). Bytes past `layout.size` are left as they are.
pub fn encode_into(
    buf: &mut [u8],
    layout: &Layout,
    order: &SubblockOrder,
    content: Content<'_>,
) -> Result<(), EncodeError> {
    if buf.len() < layout.size as usize {
        return Err(EncodeError::BufferTooSmall(buf.len(), layout.size));
    }
    order
        .validate(layout.modifier.block)
        .map_err(EncodeError::BadOrder)?;
    let bw = layout.modifier.block.width();
    let bh = layout.modifier.block.height();
    let sizes = [UNCOMPRESSED_SUBBLOCK; 16];
    buf[layout.header_bytes as usize..layout.body_offset as usize].fill(0);
    for sby in 0..layout.sb_rows {
        for sbx in 0..layout.sb_cols {
            let index = sby * layout.sb_cols + sbx;
            let payload = layout.payload_offset(index);
            let h = layout.header_offset(index) as usize;
            buf[h..h + 16].copy_from_slice(&header_block(payload, &sizes));
            let mut p = payload as usize;
            for (i, &(sx, sy)) in order.0.iter().enumerate() {
                for py in 0..4 {
                    for px in 0..4 {
                        let value = match content {
                            Content::Picture(pixel) => {
                                let x = (sbx * bw + u32::from(sx) * 4 + px).min(layout.width - 1);
                                let y = (sby * bh + u32::from(sy) * 4 + py).min(layout.height - 1);
                                pixel(x, y)
                            }
                            Content::SubblockIndex(colours) => colours[i],
                        };
                        buf[p..p + 4].copy_from_slice(&value.to_le_bytes());
                        p += 4;
                    }
                }
            }
            // Padding of a payload slot past its 16 * 64 bytes (none for
            // 32 bpp, where the slot is exactly 1024 bytes).
            let end = layout.payload_offset(index) as usize + layout.payload_stride as usize;
            buf[p..end].fill(0);
        }
    }
    Ok(())
}

/// [`encode_into`] a new zeroed buffer of `layout.size` bytes.
pub fn encode(
    layout: &Layout,
    order: &SubblockOrder,
    content: Content<'_>,
) -> Result<Vec<u8>, EncodeError> {
    let mut buf = vec![0u8; layout.size as usize];
    encode_into(&mut buf, layout, order, content)?;
    Ok(buf)
}

/// Four colours in four quadrants, the split rounded down to superblock
/// boundaries (but at least one superblock in from the left and top when the
/// picture is wide or tall enough), so that every superblock is one colour
/// and the picture does not depend on the subblock order.
pub fn quadrants(layout: &Layout, colours: [u32; 4]) -> impl Fn(u32, u32) -> u32 {
    let bw = layout.modifier.block.width();
    let bh = layout.modifier.block.height();
    let split_x = (layout.width / 2 / bw * bw).max(bw.min(layout.width));
    let split_y = (layout.height / 2 / bh * bh).max(bh.min(layout.height));
    move |x, y| {
        let right = usize::from(x >= split_x);
        let bottom = usize::from(y >= split_y);
        colours[bottom * 2 + right]
    }
}

/// True when every superblock holds one value (padding included as the
/// encoder writes it), i.e. the decoded picture does not depend on the
/// subblock order or on the pixel order inside a subblock.
pub fn superblock_uniform(layout: &Layout, pixel: &dyn Fn(u32, u32) -> u32) -> bool {
    let bw = layout.modifier.block.width();
    let bh = layout.modifier.block.height();
    for sby in 0..layout.sb_rows {
        for sbx in 0..layout.sb_cols {
            let x0 = sbx * bw;
            let y0 = sby * bh;
            let first = pixel(x0.min(layout.width - 1), y0.min(layout.height - 1));
            for y in y0..(y0 + bh).min(layout.height) {
                for x in x0..(x0 + bw).min(layout.width) {
                    if pixel(x, y) != first {
                        return false;
                    }
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: u32 = 0xffff_0000;
    const GREEN: u32 = 0xff00_ff00;
    const BLUE: u32 = 0xff00_00ff;
    const WHITE: u32 = 0xffff_ffff;

    fn m16(flags: u64) -> AfbcModifier {
        parse_modifier(modifier(BlockSize::B16x16, flags)).expect("16x16 modifier")
    }

    fn m32(flags: u64) -> AfbcModifier {
        parse_modifier(modifier(BlockSize::B32x8, flags)).expect("32x8 modifier")
    }

    /// A decoder written independently of the encoder: reads each header
    /// block, checks every size is the uncompressed code, and places the
    /// 64-byte subblocks with the given order. Returns the picture
    /// (aligned size, row-major).
    fn decode(buf: &[u8], l: &Layout, order: &SubblockOrder) -> Vec<u32> {
        let bw = l.modifier.block.width();
        let bh = l.modifier.block.height();
        let aw = l.aligned_width as usize;
        let mut out = vec![0u32; aw * l.aligned_height as usize];
        for sb in 0..(l.sb_cols * l.sb_rows) as usize {
            let hb: [u8; 16] = buf[sb * 16..sb * 16 + 16].try_into().unwrap();
            let (off, sizes) = parse_header_block(&hb);
            assert_eq!(sizes, [1u8; 16], "superblock {sb} sizes");
            let mut p = off as usize;
            let sbx = sb % l.sb_cols as usize;
            let sby = sb / l.sb_cols as usize;
            for &(sx, sy) in &order.0 {
                for py in 0..4usize {
                    for px in 0..4usize {
                        let x = sbx * bw as usize + sx as usize * 4 + px;
                        let y = sby * bh as usize + sy as usize * 4 + py;
                        let v = u32::from_le_bytes(buf[p..p + 4].try_into().unwrap());
                        out[y * aw + x] = v;
                        p += 4;
                    }
                }
            }
        }
        out
    }

    /// Every pixel distinct, so a misplaced pixel shows.
    fn gradient(x: u32, y: u32) -> u32 {
        0xff00_0000 | (y << 12) | x
    }

    #[test]
    fn modifier_values_match_drm_fourcc() {
        // DRM_FORMAT_MOD_ARM_AFBC(AFBC_FORMAT_MOD_BLOCK_SIZE_16x16) =
        // fourcc_mod_code(ARM, 1) = 0x08 << 56 | 1: the 0x0800000000000001
        // the RK3572 session refused at ADDFB2.
        assert_eq!(modifier(BlockSize::B16x16, 0), 0x0800_0000_0000_0001);
        // 32x8 | YTR | SPARSE: 0x52, inside the 0x08000000000000X2 family the
        // RK3572 lists.
        assert_eq!(
            modifier(BlockSize::B32x8, YTR | SPARSE),
            0x0800_0000_0000_0052
        );
        let m = parse_modifier(0x0800_0000_0000_00d2).unwrap();
        assert_eq!(
            (m.block, m.ytr, m.sparse, m.cbr),
            (BlockSize::B32x8, true, true, true)
        );
        let m = parse_modifier(0x0800_0000_0000_0001).unwrap();
        assert_eq!(
            (m.block, m.ytr, m.sparse, m.cbr),
            (BlockSize::B16x16, false, false, false)
        );
    }

    #[test]
    fn refuses_what_it_cannot_encode() {
        // Linear, Rockchip (vendor 0x0b, the RK3572's RFBC/tiled modifiers),
        // Arm MISC type (bits 55..52 = 1).
        for m in [
            0u64,
            0x0b10_0000_0000_0001,
            0x0b00_0000_0000_0002,
            0x0810_0000_0000_0001,
        ] {
            assert_eq!(parse_modifier(m), Err(ModifierError::NotArmAfbc(m)));
        }
        for bs in [0, BLOCK_SIZE_64X4, BLOCK_SIZE_32X8_64X4, 5] {
            let m = ARM_AFBC_PREFIX | bs;
            assert_eq!(parse_modifier(m), Err(ModifierError::BlockSize(m)));
        }
        for (flag, name) in REFUSED_FLAGS {
            let m = modifier(BlockSize::B16x16, flag | SPARSE | YTR);
            assert_eq!(
                parse_modifier(m),
                Err(ModifierError::Unsupported(m, vec![name]))
            );
        }
        let m = modifier(BlockSize::B32x8, SPLIT | SC | SPARSE);
        let err = parse_modifier(m).unwrap_err();
        assert_eq!(err, ModifierError::Unsupported(m, vec!["SPLIT", "SC"]));
        assert_eq!(
            err.to_string(),
            "modifier 0x0800000000000262: flags SPLIT|SC not encoded"
        );
        let m = modifier(BlockSize::B16x16, 1 << 13);
        assert_eq!(
            parse_modifier(m),
            Err(ModifierError::UnknownBits(m, 1 << 13))
        );
    }

    #[test]
    fn header_bytes_of_an_uncompressed_superblock() {
        // Hand-derived from the page ("Header block"): offset 0x180 in bytes
        // 0..4 little-endian; sixteen 6-bit fields of value 1 starting at bit
        // 32 set bits 32, 38, 44, ..., 122. Bytes 4..16 each hold the bits
        // 8k..8k+7: byte 4 bits 32 and 38 -> 0x41, byte 5 bit 44 -> 0x10,
        // byte 6 bit 50 -> 0x04, and the 0x41 0x10 0x04 group repeats.
        let expected: [u8; 16] = [
            0x80, 0x01, 0x00, 0x00, 0x41, 0x10, 0x04, 0x41, 0x10, 0x04, 0x41, 0x10, 0x04, 0x41,
            0x10, 0x04,
        ];
        assert_eq!(header_block(0x180, &[1; 16]), expected);
        assert_eq!(parse_header_block(&expected), (0x180, [1; 16]));
        // Field positions: size 5 in subblock 5 straddles the two 64-bit
        // halves (Mesa: (u64[0] >> 62) | (u64[1] << 2)).
        let mut sizes = [0u8; 16];
        sizes[5] = 0x3f;
        let hb = header_block(0, &sizes);
        assert_eq!(hb, {
            let mut e = [0u8; 16];
            e[7] = 0xc0; // bits 62, 63
            e[8] = 0x0f; // bits 64..67
            e
        });
        sizes[15] = 0x2a;
        let (_, back) = parse_header_block(&header_block(7, &sizes));
        assert_eq!(back, sizes);
    }

    #[test]
    fn encoded_header_and_body_of_a_known_buffer() {
        // 32x16 AFBC 16x16 SPARSE: 2x1 superblocks, header 32 bytes, body at
        // 128, payloads at 128 and 1152, size 2176.
        let l = Layout::new(32, 16, m16(SPARSE | YTR)).unwrap();
        assert_eq!((l.sb_cols, l.sb_rows, l.header_bytes), (2, 1, 32));
        assert_eq!((l.body_offset, l.payload_stride, l.size), (128, 1024, 2176));
        let pic = quadrants(&l, [RED, GREEN, BLUE, WHITE]);
        let buf = encode(
            &l,
            &l.modifier.block.default_order(),
            Content::Picture(&pic),
        )
        .unwrap();
        assert_eq!(buf.len(), 2176);
        assert_eq!(
            &buf[0..16],
            &[
                0x80, 0, 0, 0, 0x41, 0x10, 0x04, 0x41, 0x10, 0x04, 0x41, 0x10, 0x04, 0x41, 0x10,
                0x04
            ]
        );
        assert_eq!(
            &buf[16..32],
            &[
                0x80, 4, 0, 0, 0x41, 0x10, 0x04, 0x41, 0x10, 0x04, 0x41, 0x10, 0x04, 0x41, 0x10,
                0x04
            ]
        );
        assert!(buf[32..128].iter().all(|&b| b == 0), "header padding");
        // 16 rows: split_y = max(8 / 16 * 16, 16) = 16, so all top: left
        // superblock red, right superblock green, every byte of each payload.
        for (base, colour) in [(128usize, RED), (1152, GREEN)] {
            for px in buf[base..base + 1024].chunks(4) {
                assert_eq!(u32::from_le_bytes(px.try_into().unwrap()), colour);
            }
        }
        // XR24 red as stored: B, G, R, X.
        assert_eq!(&buf[128..132], &[0x00, 0x00, 0xff, 0xff]);
    }

    #[test]
    fn round_trip_both_block_sizes_and_orders() {
        for m in [m16(0), m16(SPARSE | YTR | CBR), m32(0), m32(SPARSE | YTR)] {
            let l = Layout::new(64, 32, m).unwrap();
            let order = m.block.default_order();
            let buf = encode(&l, &order, Content::Picture(&gradient)).unwrap();
            let out = decode(&buf, &l, &order);
            for y in 0..32 {
                for x in 0..64 {
                    assert_eq!(out[(y * 64 + x) as usize], gradient(x, y), "{m:?} {x},{y}");
                }
            }
            // The diagnostic content: subblock i is colour i wherever the
            // order puts it.
            let colours: [u32; 16] = std::array::from_fn(|i| 0xff00_0000 | i as u32);
            let buf = encode(&l, &order, Content::SubblockIndex(&colours)).unwrap();
            let out = decode(&buf, &l, &order);
            for (i, &(sx, sy)) in order.0.iter().enumerate() {
                let x = u32::from(sx) * 4 + 1;
                let y = u32::from(sy) * 4 + 2;
                assert_eq!(out[(y * 64 + x) as usize], colours[i]);
            }
        }
    }

    #[test]
    fn subblock_order_tables() {
        let o16 = BlockSize::B16x16.default_order();
        o16.validate(BlockSize::B16x16).unwrap();
        // The grid drawn in the ORDER_16X16 comment.
        let grid = [[2, 1, 14, 13], [3, 0, 15, 12], [4, 7, 8, 11], [5, 6, 9, 10]];
        for (i, &(x, y)) in o16.0.iter().enumerate() {
            assert_eq!(grid[y as usize][x as usize], i);
        }
        BlockSize::B32x8
            .default_order()
            .validate(BlockSize::B32x8)
            .unwrap();
        assert!(o16.validate(BlockSize::B32x8).is_err(), "y 3 outside 32x8");
        let mut dup = o16;
        dup.0[1] = dup.0[0];
        assert!(dup.validate(BlockSize::B16x16).is_err());
        let l = Layout::new(16, 16, m16(0)).unwrap();
        assert!(matches!(
            encode(&l, &dup, Content::Picture(&gradient)),
            Err(EncodeError::BadOrder(_))
        ));
        // A different, valid order still round-trips with that order.
        let raster = SubblockOrder(std::array::from_fn(|i| ((i % 4) as u8, (i / 4) as u8)));
        let buf = encode(&l, &raster, Content::Picture(&gradient)).unwrap();
        let out = decode(&buf, &l, &raster);
        assert_eq!(out[5 * 16 + 9], gradient(9, 5));
        // Raster order puts pixel (4, 0) at payload byte 64 (subblock 1).
        assert_eq!(
            u32::from_le_bytes(buf[l.body_offset as usize + 64..][..4].try_into().unwrap()),
            gradient(4, 0)
        );
    }

    #[test]
    fn sizes_for_odd_frames() {
        // 1920x1080, 16x16: 120x68 superblocks (1080 -> 1088), header 130560
        // bytes (already a multiple of 128), body 8355840.
        let l = Layout::new(1920, 1080, m16(SPARSE)).unwrap();
        assert_eq!((l.sb_cols, l.sb_rows), (120, 68));
        assert_eq!(
            (l.aligned_width, l.aligned_height, l.pitch),
            (1920, 1088, 7680)
        );
        assert_eq!((l.header_bytes, l.body_offset), (130_560, 130_560));
        assert_eq!(l.size, 130_560 + 8160 * 1024);
        assert_eq!(l.kernel_min_size, l.size);
        // 1920x1080, 32x8: 60x135 superblocks, no vertical padding; header
        // 8100 * 16 = 129600 bytes, a multiple of 64 but not of 128, so the
        // body starts at 129664 and the buffer is 64 bytes above the
        // kernel's minimum.
        let l = Layout::new(1920, 1080, m32(0)).unwrap();
        assert_eq!((l.sb_cols, l.sb_rows, l.aligned_height), (60, 135, 1080));
        assert_eq!((l.header_bytes, l.body_offset), (129_600, 129_664));
        assert_eq!(l.size, 129_664 + 8100 * 1024);
        assert_eq!(l.kernel_min_size, 129_600 + 8100 * 1024);
        // 100x50, 16x16: 7x4 superblocks, header 448 -> body at 512, while
        // the kernel's minimum aligns the header to 64 only (448).
        let l = Layout::new(100, 50, m16(0)).unwrap();
        assert_eq!(
            (l.sb_cols, l.sb_rows, l.aligned_width, l.aligned_height),
            (7, 4, 112, 64)
        );
        assert_eq!((l.pitch, l.header_bytes, l.body_offset), (448, 448, 512));
        assert_eq!(
            (l.size, l.kernel_min_size),
            (512 + 28 * 1024, 448 + 28 * 1024)
        );
        assert!(l.size >= l.kernel_min_size);
        assert_eq!(l.dumb_height(), (l.size).div_ceil(448));
        // The linear check of drm_gem_fb_init_with_funcs holds too:
        // (height - 1) * pitch + width * 4 + offset <= size.
        assert!(49 * 448 + 100 * 4 <= l.size);
        // 33x9, 32x8: 2x2 superblocks; the padding repeats edge pixels.
        let l = Layout::new(33, 9, m32(SPARSE)).unwrap();
        assert_eq!(
            (l.sb_cols, l.sb_rows, l.aligned_width, l.aligned_height),
            (2, 2, 64, 16)
        );
        assert_eq!(
            (l.header_bytes, l.body_offset, l.size),
            (64, 128, 128 + 4 * 1024)
        );
        let order = l.modifier.block.default_order();
        let buf = encode(&l, &order, Content::Picture(&gradient)).unwrap();
        let out = decode(&buf, &l, &order);
        assert_eq!(out[0], gradient(0, 0));
        assert_eq!(out[8 * 64 + 32], gradient(32, 8));
        assert_eq!(out[15 * 64 + 63], gradient(32, 8));
        assert_eq!(out[3 * 64 + 40], gradient(32, 3));
        // Every buffer keeps the kernel's and the linear minimum.
        for (w, h) in [(1, 1), (17, 3), (4096, 4096), (1366, 768), (31, 33)] {
            for m in [m16(0), m32(0)] {
                let l = Layout::new(w, h, m).unwrap();
                assert!(l.size >= l.kernel_min_size);
                assert_eq!(l.body_offset % 128, 0);
                assert!(l.body_offset >= l.header_bytes);
                assert!(
                    u64::from(h - 1) * u64::from(l.pitch) + u64::from(w) * 4 <= u64::from(l.size)
                );
            }
        }
        assert_eq!(
            Layout::new(0, 10, m16(0)),
            Err(LayoutError::Dimension(0, 10))
        );
        assert!(Layout::new(4097, 10, m16(0)).is_err());
        let small = vec![0u8; 10];
        let l = Layout::new(16, 16, m16(0)).unwrap();
        let mut small = small;
        assert_eq!(
            encode_into(
                &mut small,
                &l,
                &l.modifier.block.default_order(),
                Content::Picture(&gradient)
            ),
            Err(EncodeError::BufferTooSmall(10, l.size))
        );
    }

    #[test]
    fn quadrants_are_superblock_aligned() {
        for (w, h, m) in [
            (1920, 1080, m16(0)),
            (1920, 1080, m32(0)),
            (100, 50, m16(0)),
            (33, 9, m32(0)),
        ] {
            let l = Layout::new(w, h, m).unwrap();
            let pic = quadrants(&l, [RED, GREEN, BLUE, WHITE]);
            assert!(superblock_uniform(&l, &pic), "{w}x{h}");
        }
        let l = Layout::new(1920, 1080, m16(0)).unwrap();
        let pic = quadrants(&l, [RED, GREEN, BLUE, WHITE]);
        // 1080 / 2 = 540, rounded down to 16: 528.
        assert_eq!(
            (pic(959, 527), pic(960, 527), pic(0, 528), pic(1919, 1079)),
            (RED, GREEN, BLUE, WHITE)
        );
        assert!(!superblock_uniform(&l, &gradient));
    }

    #[test]
    fn format_packing() {
        let c = Rgba(0x11, 0x22, 0x33, 0x44);
        assert_eq!(Format::Xr24.pack(c), 0xff11_2233);
        assert_eq!(Format::Ar24.pack(c), 0x4411_2233);
        assert_eq!(Format::Xb24.pack(c), 0xff33_2211);
        assert_eq!(Format::Ab24.pack(c), 0x4433_2211);
        // fourcc_code('X', 'R', '2', '4') = 0x34325258.
        assert_eq!(Format::Xr24.fourcc(), 0x3432_5258);
        assert_eq!(Format::from_name("AB24"), Some(Format::Ab24));
        assert_eq!(Format::from_name("NV12"), None);
    }
}
