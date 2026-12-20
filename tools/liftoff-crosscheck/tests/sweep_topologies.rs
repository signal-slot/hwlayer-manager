//! Pins the generated sweep frames of the committed board topologies:
//! frame and file count per family, the thinned notes, `GEN_VERSION`, and an
//! FNV-1a digest of the file text the library writes (`FrameSet::text`, files
//! of a family in generation order). Board runs of plan #465 submit these
//! frames, so a change of the generator must show here first.
//!
//! The expected values below are read from the generator (host, 2026-12-16)
//! with `Bounds::default()` (DEFAULT_SEED, DEFAULT_SAMPLES), not from a
//! board. When the generator changes on purpose, bump `GEN_VERSION` and
//! regenerate the table. Host only, no driver, no device. The
//! `rk3572-ok3572-c` entry was regenerated on 2026-12-20 (host) after the
//! C1/C3 Cluster correction of `topologies/rk3572-ok3572-c.xcheck`; the
//! generator itself is unchanged, so `GEN_VERSION` stays.

use liftoff_crosscheck::sweep::{self, Bounds, FAMILIES, GEN_VERSION};
use liftoff_crosscheck::xcheck;

/// FNV-1a 64 over bytes, continued from `h`.
fn fnv(mut h: u64, s: &str) -> u64 {
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// family, files, frames, digest of the family text.
type Fam = (&'static str, usize, usize, u64);

struct Expect {
    topology: &'static str,
    /// (family, generated, kept)
    notes: &'static [(&'static str, usize, usize)],
    families: [Fam; 7],
    files: usize,
    digest: u64,
}

const EXPECT: [Expect; 7] = [
    Expect {
        topology: "rk3588-nanopc-t6",
        notes: &[],
        families: [
            ("fill", 1, 9, 0x69acb6f8bfa843be),
            ("zperm", 1, 204, 0x97664843119505ca),
            ("fmt", 1, 106, 0x45d5233525f9b7d8),
            ("scale", 1, 12, 0xaa6683241d5e7d10),
            ("tie", 1, 12, 0x2c51bc860e295a72),
            ("alpha0", 1, 27, 0x4590b24bb779abe2),
            ("rand", 8, 200, 0x8891492513dc3afe),
        ],
        files: 14,
        digest: 0x68c42caf61182452,
    },
    Expect {
        topology: "rk3572-ok3572-c",
        notes: &[],
        families: [
            ("fill", 1, 7, 0x804eedb01a610c33),
            ("zperm", 1, 136, 0x6d9288116f0a3029),
            ("fmt", 1, 78, 0x41fa59e33479413a),
            ("scale", 1, 12, 0xa859615dd6c97ccc),
            ("tie", 1, 12, 0x41a1128ec107dacd),
            ("alpha0", 1, 21, 0x0bf0ec3ec2dfc167),
            ("rand", 6, 200, 0xc4ae715859697165),
        ],
        files: 12,
        digest: 0x3b1490c77c80f141,
    },
    Expect {
        topology: "bcm2712",
        notes: &[("zperm", 504, 500)],
        families: [
            ("fill", 1, 15, 0x68f5e5f3bab5e382),
            ("zperm", 2, 500, 0xdd53a8ab0b65259b),
            ("fmt", 1, 64, 0x4be4399781b1559e),
            ("scale", 1, 12, 0x97990a7185149a66),
            ("tie", 1, 12, 0xe1703b524a9b16a6),
            ("alpha0", 1, 45, 0x90a8a14ed2064fef),
            ("rand", 13, 200, 0x280d570a745a7709),
        ],
        files: 20,
        digest: 0xb6b5d132b9b0fe71,
    },
    Expect {
        topology: "bcm2711-rpi4",
        notes: &[("zperm", 568, 500)],
        families: [
            ("fill", 1, 16, 0xff94ab40688a1698),
            ("zperm", 2, 500, 0xa9f572a3c2d37b09),
            ("fmt", 1, 64, 0xb238f376506189dc),
            ("scale", 1, 12, 0xebf058751c2e66d8),
            ("tie", 1, 12, 0xe4dc56cbe5d263cf),
            ("alpha0", 1, 48, 0xc104807985a9ed2e),
            ("rand", 15, 200, 0xaeb6f72acddf85df),
        ],
        files: 22,
        digest: 0x8da36558dd31fd91,
    },
    Expect {
        topology: "bcm2711-reterminal",
        notes: &[("zperm", 568, 500)],
        families: [
            ("fill", 1, 16, 0x20407ec25106146a),
            ("zperm", 2, 500, 0x4c1aa576c6f4d0cc),
            ("fmt", 1, 64, 0x97e0e189f2dedb12),
            ("scale", 1, 12, 0xf5c6799c8cb6d29e),
            ("tie", 1, 12, 0x97f1cc79514f3004),
            ("alpha0", 1, 48, 0xaf79038bb3df7be2),
            ("rand", 15, 200, 0xf0e3b1d5e6d67706),
        ],
        files: 22,
        digest: 0xb26bbb1ffddacd84,
    },
    Expect {
        topology: "stm32mp257f-dk",
        notes: &[],
        families: [
            ("fill", 1, 5, 0xe6a3c2ce217f6d6e),
            ("zperm", 1, 84, 0x99e15f7cf0960b23),
            ("fmt", 1, 48, 0x7d044ec1e539dde0),
            ("scale", 1, 12, 0x19dd16126d4db5b1),
            ("tie", 1, 12, 0x9dea04497b37e622),
            ("alpha0", 1, 15, 0x101d2ea3e00c2f47),
            ("rand", 5, 200, 0x31d98eeff5c1a6a2),
        ],
        files: 11,
        digest: 0x99ada6426fd44dab,
    },
    Expect {
        topology: "stm32mp257",
        notes: &[],
        families: [
            ("fill", 1, 5, 0x2d634163e73d7fb6),
            ("zperm", 1, 84, 0x288e53c0d195a80f),
            ("fmt", 1, 48, 0x6c18246c794b1510),
            ("scale", 1, 12, 0x51c6ce3a3f5a3f5d),
            ("tie", 1, 12, 0xbbc405daeed65736),
            ("alpha0", 1, 15, 0xe111fe14b801523b),
            ("rand", 5, 200, 0xcd699ee972d9a282),
        ],
        files: 11,
        digest: 0xa8140a7c0289780b,
    },
];

#[test]
fn generator_version_is_pinned() {
    assert_eq!(GEN_VERSION, 1);
    assert_eq!(Bounds::default().seed, sweep::DEFAULT_SEED);
    assert_eq!(Bounds::default().samples, sweep::DEFAULT_SAMPLES);
}

#[test]
fn generated_sets_match_the_pins() {
    for e in &EXPECT {
        let path = format!(
            "{}/topologies/{}.xcheck",
            env!("CARGO_MANIFEST_DIR"),
            e.topology
        );
        let text = std::fs::read_to_string(&path).unwrap_or_else(|er| panic!("{path}: {er}"));
        let x = xcheck::read(&text).unwrap_or_else(|er| panic!("{path}: {er:?}"));
        let (sets, notes) = sweep::generate_with_notes(&x, e.topology, Bounds::default());
        let t = e.topology;

        let got_notes: Vec<_> = notes
            .iter()
            .map(|n| (n.family, n.generated, n.kept))
            .collect();
        assert_eq!(got_notes, e.notes, "{t}: thinned notes");

        for (i, &(fam, files, frames, digest)) in e.families.iter().enumerate() {
            assert_eq!(FAMILIES[i], fam, "{t}: family order");
            let own: Vec<_> = sets.iter().filter(|s| s.family == fam).collect();
            let n: usize = own.iter().map(|s| s.xcheck.frames.len()).sum();
            let h = own
                .iter()
                .fold(0xcbf2_9ce4_8422_2325, |h, s| fnv(h, &s.text));
            assert_eq!((own.len(), n), (files, frames), "{t}: {fam} files, frames");
            assert_eq!(h, digest, "{t}: {fam} digest {h:#018x}");
        }

        let h = sets
            .iter()
            .fold(0xcbf2_9ce4_8422_2325, |h, s| fnv(h, &s.text));
        assert_eq!(sets.len(), e.files, "{t}: files");
        assert_eq!(h, e.digest, "{t}: digest {h:#018x}");
    }
}
