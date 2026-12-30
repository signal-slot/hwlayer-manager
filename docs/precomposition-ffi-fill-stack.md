# Stack frames of `ce_present_multi` and `ce_fill_buffer`

Date: 2026-12-26. Plan #497, item ffi-stack-measure (replaces the earlier
"not measured" version written by item ffi-fill).

These are **host-build compiler figures** (`-Z emit-stack-sizes`) of the
two pre-composition C entry points, `ce_present_multi`
(`docs/precomposition-q10-multi.md`) and `ce_fill_buffer`
(`docs/precomposition-q10-stopped-producer.md` §5), from a host build of
`composition-ffi-staticlib`. They are **not board figures** and say nothing
about the real stack use of a thread on an R5F or a Cortex-M7.

## Result (2026-12-26)

    armv7r-none-eabihf:
      ce_present_multi  frame=6488 bytes, depth not-bounded (no frame figure for __aeabi_memclr8)
      ce_fill_buffer    frame=656 bytes,  depth not-bounded (indirect call in ce_fill_buffer)
    thumbv7em-none-eabihf:
      measured 2026-12-30, see "thumbv7em-none-eabihf" below

`frame` is the compiler's own stack size for the function. `depth` (the
sum down the call graph) is not bounded for either function, so no depth
figure is given; the frame figures are lower bounds of the real use.

## What was run

Commit `0ca9ac73`. Toolchain: nightly `rustc 1.103.0-nightly (6f5af70d5
2026-12-25)` with the `armv7r-none-eabihf` target, and `llvm-readobj` and
`llvm-objdump` from the `llvm-tools` component. Both were added with
rustup for the user (`rustup toolchain install nightly --profile minimal -c
llvm-tools -t armv7r-none-eabihf -t thumbv7em-none-eabihf`); nothing
system-wide. The stable route gave the same numbers: stable `rustc 1.100.1
(20ddd0171 2026-11-25)` with `STACK_TOOLCHAIN=stable
STACK_RUSTC_BOOTSTRAP=1`.

    $ RUSTUP_AUTO_INSTALL=0 sh scripts/measure-ffi-stack-armv7r.sh
    # rustc: rustc 1.103.0-nightly (6f5af70d5 2026-12-25)
    STACK ce_fill_buffer frame=656 depth=not-bounded (indirect call in ce_fill_buffer)
    STACK ce_present_multi frame=6488 depth=not-bounded (no frame figure for __aeabi_memclr8)

`RUSTUP_AUTO_INSTALL=0` stops rustup from auto-installing a nightly on a
node that lacks one.

## thumbv7em-none-eabihf (2026-12-30)

Every number in this section is a **compiler figure, 2026-12-30, `rustc
1.100.1 (20ddd0171 2026-11-25)`, commit `21e6ea43`; not a board figure**.
The target is that of a Cortex-M7 such as the RT1170's. Release,
`--no-default-features --features panic-handler`. Two builds:

- **app**: the `cargo build` of `tests/board/rt1170_blend_bench` (release
  profile as is, 16 codegen units). Use these for the board app.
- **cgu1**: `-C codegen-units=1`, the setting of
  `scripts/measure-ffi-stack-armv7r.sh`, so comparable with 2026-12-26.

armv7r was rebuilt the same way at the same commit; its cgu1 frames of
`ce_present_multi` (6488) and `ce_fill_buffer` (656) equal those of
2026-12-26.

### Own frame, bytes

| function | thumbv7em app | thumbv7em cgu1 | armv7r app | armv7r cgu1 |
|---|---:|---:|---:|---:|
| `ce_present_multi` | 5720 | 6488 | 5720 | 6488 |
| `ce_fill_buffer` | 72 | 656 | 72 | 656 |
| `ce_blend` | 192 | 192 | 176 | 176 |
| `ce_blend_touched_ranges` | 152 | 152 | 152 | 152 |
| `ce_blend_map_words` | 8 | 8 | 8 | 8 |

No C entry point only builds a coverage map. `ce_blend` rebuilds it inside
the call (`blend_with_map`, part of its chain below); `ce_blend_map_words`
only returns the size of the array.

### Deepest call chain inside the library, bytes

Sum of the frames down the deepest chain, the entry point included. "Panic"
is the same with the paths into `core`'s panics and the halting handler.

| function | thumbv7em app | panic | thumbv7em cgu1 | panic | armv7r app | panic | armv7r cgu1 | panic |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `ce_present_multi` | **16392** | 16464 | 15224 | 15296 | 16432 | 16504 | 15392 | 15464 |
| `ce_fill_buffer` | **840** | 840 | 944 | 944 | 832 | 832 | 912 | 928 |
| `ce_blend` | **528** | 600 | 528 | 600 | 520 | 592 | 512 | 584 |
| `ce_blend_touched_ranges` | **424** | 496 | 424 | 496 | 416 | 488 | 416 | 488 |
| `ce_blend_map_words` | **8** | 8 | 8 | 8 | 8 | 8 | 8 | 8 |

The chains of the thumbv7em app build (frame in brackets):

- `ce_present_multi`: `ce_present_multi` (5720) → `validate_with` (1944) →
  `validate_into` (176) → `plan_frame` (1968) → `plan_frame` (256) →
  `plan_frame` (2440) → `Search::descend` (136, **recursive**) →
  `DisplayBackend::check` (1568) → `Plan::assignments` (8). That is 14216
  with one `descend` frame. `descend` calls itself once per layer it places,
  and each layer takes a different plane, so there are at most
  min(layers, planes) further frames of 136. With `MAX_LAYERS` =
  `MAX_PLANES` = 16 the worst case is 14216 + 16 × 136 = **16392**. The
  bound is read from `crates/composition-core/src/planner.rs`, not from the
  compiler. (armv7r cgu1 has a `descend` frame of 144, the other three
  builds 136.)
- `ce_fill_buffer`: `ce_fill_buffer` (72) → `Engine::fill_buffer` (88) →
  `CBlender::blend` (680). The last step is a `&mut dyn Blender` call,
  added by hand (below). The C `blend` callback runs on top of these 840.
- `ce_blend`: `ce_blend` (192) → `blend_with_map` (96) →
  `composition_blend::blend` (160) → its closure (80).
- `ce_blend_touched_ranges`: `ce_blend_touched_ranges` (152) →
  `write_ranges` (176) → `composition_blend::touched_ranges` (96).

### What the figures leave out

- **C callbacks.** `ce_present_multi` calls the backend's functions and the
  registered blender, `ce_fill_buffer` the blender it is given. Their stack
  comes on top of the depth at the call, at most the figure above plus the
  callback's own use. `ce_blend`, `ce_blend_touched_ranges` and
  `ce_blend_map_words` call none. That the other register-indirect calls in
  the library's chains are all C callbacks is inferred from the source.
- **Interrupts.** Under Zephyr the handlers run on the interrupt stack, but
  the exception entry stacks a frame on the interrupted thread's stack: 32
  bytes, or 104 with floating-point context, plus up to 4 of alignment
  (Armv7-M architecture, from memory; not checked here).
- **Floating-point context.** None of the chains above has a `vpush`; the
  only floating-point cost is the larger exception frame just named.
- The caller's own frames, and anything the C application does.

### Against the blend bench's main stack

`tests/board/rt1170_blend_bench/prj.conf` sets
`CONFIG_MAIN_STACK_SIZE=8192`. `ce_blend` needs at most 600 bytes, 708 with
one floating-point exception frame and alignment, leaving 7484 for `main`
and its callees above the call (not measured). **Enough for `ce_blend`
(inferred).** It would **not** be enough for `ce_present_multi` (16392
before any callback), which that app does not call.

### Method and commands

The script of the armv7r figures has its target built in, so its build and
read-out are repeated by hand, its parser (`--report`) included. Its
`depth` stays `not-bounded` where a callee is a `compiler_builtins` routine
without a frame figure. The chains therefore come from the disassembly: the
program below adds up each function's `push`, `vpush`, pre-indexed store and
`sub sp` instructions and follows the call relocations. It also follows a
`bl` to the function's own start, which has no relocation (that is how
`descend` recurses). In all four builds its frame equals `.stack_sizes` for
every function that has an entry (the `check:` line).

Run from the repository root. `llvm-tools` is added for the user with
rustup; nothing in the repository changes.

    rustup component add llvm-tools
    W=${TMPDIR:?}/stack-v7em; mkdir -p $W
    cat > $W/chains.py <<'EOF'
    # usage: python3 -I chains.py calls.txt sizes.txt   (llvm-objdump -dr, llvm-readobj --stack-sizes)
    import re, sys, functools
    own, edges, indirect, odd = {}, {}, {}, []
    cur = None
    def regs(s):                       # "{r4, r5, lr}" / "{d8, d9}" -> bytes
        n = 0
        for p in s.strip('{}').split(','):
            r = [x.strip() for x in p.split('-')]
            size = 8 if r[0].startswith('d') else 4
            n += size * (int(r[-1][1:]) - int(r[0][1:]) + 1 if len(r) == 2 else 1)
        return n
    for line in open(sys.argv[1]):
        m = re.match(r'[0-9a-f]+ <(.+)>:$', line)
        if m:
            cur = m.group(1); own[cur] = 0; edges[cur] = set(); indirect[cur] = []; continue
        if not cur: continue
        if re.search(r'\tblx?\s+0x0 <' + re.escape(cur) + '>', line): edges[cur].add(cur)   # self-call, no relocation
        m = re.search(r'R_ARM_(?:THM_CALL|THM_JUMP\d+|CALL|JUMP24)\s+(\S+)', line)
        if m: edges[cur].add(re.sub(r'^\.text(\.unlikely)?\.', '', m.group(1))); continue
        p = line.split('\t')
        if len(p) < 2: continue
        op = p[1].strip(); args = p[2].split('@')[0].strip() if len(p) > 2 else ''
        if op in ('push', 'push.w', 'vpush'): own[cur] += regs(args)
        elif op.startswith('stmdb') and args.startswith('sp!'): own[cur] += regs(args[4:])
        elif re.match(r'(str|vstr)', op) and re.search(r'\[sp, #-(\w+)\]!', args):
            own[cur] += int(re.search(r'\[sp, #-(\w+)\]!', args).group(1), 0)
        elif re.match(r'subw?(\.w)?$', op) and re.match(r'sp, (sp, )?[^r]', args):   # not 'sp, r11, #n' (epilogue)
            m = re.search(r'#(\w+)$', args)
            if m: own[cur] += int(m.group(1), 0)
            else: odd.append((cur, line.strip()))
        elif (re.match(r'blx', op) and re.match(r'(r\d+|ip|r12|lr)$', args)) or \
             (op == 'bx' and args != 'lr'):
            indirect[cur].append(line.strip())
    ss, names = {}, []
    for line in open(sys.argv[2]):
        t = line.strip()
        if t.startswith('Functions: ['): names = t[12:-1].split(', ')
        elif t.startswith('Size:'):
            for n in names: ss[n] = int(t.split()[1], 0)
    both = [f for f in own if f in ss]
    diff = [(f, own[f], ss[f]) for f in both if own[f] != ss[f]]
    print(f'check: {len(both)-len(diff)} of {len(both)} functions with a .stack_sizes entry agree')
    for d in diff[:10]: print('  differs', d)

    # extra edges for calls through a Rust trait object (name the targets by hand)
    for a in sys.argv[3:]:
        src, dst = a.split('=')
        for f in own:
            if src in f: edges[f] |= {g for g in own if dst in g}

    PANIC = re.compile(r'panic|_fail')
    def short(f):
        if not f.startswith('_R'): return f
        f = re.sub(r'Cs[0-9A-Za-z]+_', '_', f)          # crate hashes
        out, i = [], 0
        while i < len(f):
            m = re.compile(r'(\d+)_?').match(f, i)
            if m and i and not f[i-1].isdigit() and f[i-1] not in 'Bs':
                n = int(m.group(1)); w = f[m.end():m.end()+n]
                if re.match(r'[a-z_A-Z]', w) and len(w) == n and not w.startswith('Cs'):
                    out.append(w); i = m.end() + n; continue
            i += 1
        return '::'.join(out[-3:])
    def walk(root, panics):
        seen, stack, unknown, ind, cyc = {}, set(), set(), set(), set()
        def go(f):
            if f in seen: return seen[f]
            if f not in own: unknown.add(f); return (0, [])
            stack.add(f)
            if indirect[f]: ind.add(f)
            best = (0, [])
            for g in sorted(edges[f]):
                if g == f or g in stack: cyc.add(g); continue   # counted once, see the page
                if not panics and PANIC.search(g): continue
                r = go(g)
                if r[0] > best[0]: best = r
            stack.discard(f)
            seen[f] = (own[f] + best[0], [f] + best[1])
            return seen[f]
        return go(root), unknown, ind, cyc
    for root in ['ce_present_multi','ce_fill_buffer','ce_blend','ce_blend_touched_ranges','ce_blend_map_words']:
        print(f'== {root}: own {own[root]}')
        for panics in (False, True):
            (total, chain), unknown, ind, cyc = walk(root, panics)
            print(f'  {"all paths" if panics else "without panic paths"}: {total} bytes')
            for f in chain: print(f'     {own[f]:6d}  {short(f)}')
        print('  unresolved:', sorted(short(f) for f in unknown), 'recursive:', sorted(f'{short(f)} frame {own[f]}' for f in cyc))
        print('  register-indirect sites in:', sorted(f'{short(f)} x{len(indirect[f])}' for f in ind))
    print('non-constant sp adjustments:', odd)
    EOF
    L=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin
    for t in thumbv7em-none-eabihf armv7r-none-eabihf; do
    for b in app cgu1; do
      f="-Z emit-stack-sizes"; [ $b = cgu1 ] && f="$f -C codegen-units=1"
      d=$W/$t-$b
      RUSTC_BOOTSTRAP=1 RUSTFLAGS="$f" CARGO_TARGET_DIR=$d cargo build --locked \
        -p composition-ffi-staticlib --no-default-features --features panic-handler \
        --target $t --release
      lib=$d/$t/release/libcomposition_engine.a
      $L/llvm-readobj --stack-sizes $lib > $d/sizes.txt 2> $d/readobj.err
      $L/llvm-objdump -dr $lib > $d/calls.txt 2> $d/objdump.err
      echo "== $t $b"
      sh scripts/measure-ffi-stack-armv7r.sh --report $d/sizes.txt $d/calls.txt |
        grep -E 'ce_(present_multi|fill_buffer|blend)'
      python3 -I $W/chains.py $d/calls.txt $d/sizes.txt \
        commit_with_blenderBZ_=7Blender5blend CBackendE11fill_bufferBZ_=7Blender5blend
    done; done

The app's plain build (no `RUSTFLAGS`) and the thumbv7em app build above
have the same `llvm-objdump -dr` output, apart from the archive's path
(compared 2026-12-30). The two arguments after `sizes.txt` are the
hand-added targets of the `dyn Blender` calls.

### Check by hand

`ce_blend`, thumbv7em app build, `llvm-objdump -dr`:

    00000000 <ce_blend>:
           0: b5f0          push    {r4, r5, r6, r7, lr}
           2: af03          add     r7, sp, #0xc
           4: e92d 0f00     push.w  {r8, r9, r10, r11}
           8: b0a7          sub     sp, #0x9c

5 × 4 + 4 × 4 + 0x9c (156) = 20 + 16 + 156 = **192**, the figure in the
table.
