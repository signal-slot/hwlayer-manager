#!/bin/sh
# Prepare a pinned Ubuntu 24.04 (noble) kernel image and module tree for
# scripts/vkms-vm-test.sh, which boots them in QEMU. No sudo, no module is
# loaded, and the host's /boot, /lib/modules, udev and DRM are never touched:
# everything is written below the work directory.
#
# Usage: scripts/ci-vkms-kernel.sh [DIR]
#        scripts/ci-vkms-kernel.sh --print-pin
#   DIR  work directory (created if needed). Default: $CI_VKMS_DIR, else
#        ${RUNNER_TEMP:-$TMPDIR}/ci-vkms. With none of these set the script
#        fails. A DIR below /tmp or /var/tmp is refused.
#   --print-pin  print the pinned version, URLs and sha256s, then exit.
#
# Steps:
#   1. Get the three pinned .debs into DIR/debs: from $CI_VKMS_DEB_DIR when set
#      (offline mode, never downloads), else reuse DIR/debs from an earlier
#      run, else download from $CI_VKMS_MIRROR (pool path), falling back to
#      Launchpad's primary archive file links for superseded versions.
#   2. Check all three with `sha256sum -c` against the pins. Any mismatch
#      aborts before anything is extracted.
#   3. Extract into DIR/root with ar x plus tar (data.tar.zst/.xz/.gz), not
#      dpkg, so no root and no dpkg are needed.
#   4. Decompress every .ko.zst/.ko.xz/.ko.gz to .ko, then rewrite modules.dep
#      to the .ko names: `depmod -b DIR/root <version>` when depmod exists,
#      else sed on the packaged modules.dep with the stale modules.*.bin
#      indexes removed. Check that vkms.ko is present, that modules.dep lists
#      no compressed module, and that every name in vkms's modinfo depends= is
#      either on its modules.dep line or built in.
#   5. Publish DIR/bzImage (a plain readable copy of the vmlinuz) and
#      DIR/modules/<version> (the module tree), remove DIR/root, and print
#      exactly two lines on stdout (all progress goes to stderr):
#        VKMS_KERNEL=<DIR>/bzImage
#        VKMS_MODULES=<DIR>/modules/<version>
#      and append the same two lines to "$GITHUB_ENV" when it is set.
#      DIR/root, DIR/bzImage and DIR/modules are removed before step 1, so a
#      failed run never leaves an older result behind.
#
# Environment:
#   CI_VKMS_DIR       work directory when DIR is not given
#   CI_VKMS_DEB_DIR   offline mode: directory holding the three pinned .debs
#   CI_VKMS_MIRROR    archive base URL (default http://archive.ubuntu.com/ubuntu);
#                     the pinned pool path is appended
#   CI_VKMS_FALLBACK  file base URL tried after the mirror, file name appended
#                     (default https://launchpad.net/ubuntu/+archive/primary/+files);
#                     set it empty to disable the fallback
#   CI_VKMS_PIN_FILE  test only: a file in the pin format below that replaces
#                     the built-in pins (a warning is printed when it is used)
#
# Exit: 0 success; 1 download, checksum or verification failure;
#       2 usage error or missing tool.
#
# vkms is a virtual device: whatever runs on this kernel is a virtual-device
# result and never a hardware result. See scripts/ci-vkms-kernel-README.md.
set -eu
# Untranslated tool messages: the FAILED lines of sha256sum -c are parsed.
LC_ALL=C
export LC_ALL

# The pin. Format, one record per line:
#   kernel <uname -r of the build>
#   deb <file name> <pool path below the archive base> <sha256>
# sha256 values are the SHA256 fields of the noble-updates main amd64
# Packages index (see the README for how to bump them).
builtin_pins() {
    cat <<'PIN'
kernel 6.8.0-149-generic
deb linux-image-unsigned-6.8.0-149-generic_6.8.0-149.149_amd64.deb pool/main/l/linux/linux-image-unsigned-6.8.0-149-generic_6.8.0-149.149_amd64.deb a82f22e04caa71f07f2a30e060f79d6221612f8f7abd6f4b791ca515cbec8157
deb linux-modules-6.8.0-149-generic_6.8.0-149.149_amd64.deb pool/main/l/linux/linux-modules-6.8.0-149-generic_6.8.0-149.149_amd64.deb 5bc3ca74124d8da40206a21221d088d5a2505ae7facb593bab87ca42fda91063
deb linux-modules-extra-6.8.0-149-generic_6.8.0-149.149_amd64.deb pool/main/l/linux/linux-modules-extra-6.8.0-149-generic_6.8.0-149.149_amd64.deb 0b890878fb95315151299fa4106f86be206ddd77a3116ffff18a02f01b83a5a6
PIN
}

mirror=${CI_VKMS_MIRROR:-http://archive.ubuntu.com/ubuntu}
mirror=${mirror%/}
fallback=${CI_VKMS_FALLBACK-https://launchpad.net/ubuntu/+archive/primary/+files}
fallback=${fallback%/}
deb_dir=${CI_VKMS_DEB_DIR:-}

say() { printf 'ci-vkms-kernel: %s\n' "$1" >&2; }
fail1() { printf 'ci-vkms-kernel: error: %s\n' "$1" >&2; exit 1; }
fail2() { printf 'ci-vkms-kernel: error: %s\n' "$1" >&2; exit 2; }
need() { command -v "$1" >/dev/null 2>&1 || fail2 "missing tool: $1"; }
usage() {
    printf 'usage: %s [DIR] | --print-pin\n' "$0" >&2
}

pins() {
    if [ -n "${CI_VKMS_PIN_FILE:-}" ]; then
        cat "$CI_VKMS_PIN_FILE"
    else
        builtin_pins
    fi
}

print_pin=0
dir=
for arg in "$@"; do
    case $arg in
        --print-pin) print_pin=1 ;;
        -h|--help) usage; exit 0 ;;
        -*) usage; fail2 "unknown option: $arg" ;;
        *)
            [ -z "$dir" ] || { usage; fail2 "more than one DIR"; }
            dir=$arg
            ;;
    esac
done

if [ -n "${CI_VKMS_PIN_FILE:-}" ]; then
    [ -r "$CI_VKMS_PIN_FILE" ] || fail2 "CI_VKMS_PIN_FILE not readable: $CI_VKMS_PIN_FILE"
    say "warning: using test pins from CI_VKMS_PIN_FILE, not the built-in pin"
fi

version=$(pins | sed -n 's/^kernel  *\([^ ]*\) *$/\1/p' | sed -n 1p)
[ -n "$version" ] || fail2 "the pin has no kernel line"
ndebs=$(pins | grep -c '^deb ' || true)
[ "$ndebs" -gt 0 ] || fail2 "the pin has no deb lines"
pins | grep '^deb ' | while read -r _ name path sum; do
    case $sum in
        *[!0-9a-f]*|'') fail2 "bad sha256 in pin for $name" ;;
    esac
    [ ${#sum} -eq 64 ] || fail2 "bad sha256 length in pin for $name"
    case $name in */*|'') fail2 "bad file name in pin: $name" ;; esac
    [ -n "$path" ] || fail2 "no pool path in pin for $name"
done

if [ "$print_pin" -eq 1 ]; then
    [ -z "$dir" ] || { usage; fail2 "--print-pin takes no DIR"; }
    printf 'kernel: %s\n' "$version"
    pins | grep '^deb ' | while read -r _ name path sum; do
        printf 'deb: %s\n' "$name"
        printf '  url: %s/%s\n' "$mirror" "$path"
        [ -z "$fallback" ] || printf '  fallback: %s/%s\n' "$fallback" "$name"
        printf '  sha256: %s\n' "$sum"
    done
    exit 0
fi

if [ -z "$dir" ]; then
    if [ -n "${CI_VKMS_DIR:-}" ]; then
        dir=$CI_VKMS_DIR
    elif [ -n "${RUNNER_TEMP:-}" ]; then
        dir=$RUNNER_TEMP/ci-vkms
    elif [ -n "${TMPDIR:-}" ]; then
        dir=$TMPDIR/ci-vkms
    else
        usage
        fail2 "no work directory: give DIR or set CI_VKMS_DIR, RUNNER_TEMP or TMPDIR"
    fi
fi

need sha256sum
need find
need ar
need tar
if [ -z "$deb_dir" ]; then
    command -v curl >/dev/null 2>&1 || command -v wget >/dev/null 2>&1 ||
        fail2 "missing tool: curl or wget (or set CI_VKMS_DEB_DIR for offline mode)"
fi

mkdir -p "$dir" || fail1 "cannot create $dir"
abs=$(cd "$dir" && pwd -P) || fail1 "cannot resolve $dir"
case $abs/ in
    /tmp/*|/var/tmp/*) fail2 "refusing a work directory below /tmp or /var/tmp: $abs" ;;
esac
debs=$abs/debs
root=$abs/root
mkdir -p "$debs"
# Drop the outputs of an earlier run, so a failure below never leaves them.
rm -rf "$root" "$abs/bzImage" "$abs/modules"
say "kernel $version, work directory $abs"

fetch() { # <url> <dest>
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --retry 3 -o "$2" "$1"
    else
        wget -q -O "$2" "$1"
    fi
}

# 1. Collect the .debs in DIR/debs.
sums=$abs/SHA256SUMS
: > "$sums"
pins | grep '^deb ' | while read -r _ name path sum; do
    printf '%s  %s\n' "$sum" "$name" >> "$sums"
    if [ -n "$deb_dir" ]; then
        [ -f "$deb_dir/$name" ] ||
            fail1 "offline mode: $name not found in CI_VKMS_DEB_DIR ($deb_dir)"
        if cp "$deb_dir/$name" "$debs/$name.part"; then
            mv "$debs/$name.part" "$debs/$name" || fail1 "cannot copy $name"
        else
            fail1 "cannot copy $name"
        fi
        say "offline: using $deb_dir/$name"
        continue
    fi
    if [ -f "$debs/$name" ]; then
        if (cd "$debs" && printf '%s  %s\n' "$sum" "$name" | sha256sum -c --status); then
            say "reusing $name"
            continue
        fi
        say "cached $name does not match the pin; downloading it again"
        rm -f "$debs/$name"
    fi
    url=$mirror/$path
    say "downloading $url"
    if ! fetch "$url" "$debs/$name.part"; then
        rm -f "$debs/$name.part"
        [ -n "$fallback" ] || fail1 "download failed: $url"
        url=$fallback/$name
        say "mirror failed; trying $url"
        fetch "$url" "$debs/$name.part" || { rm -f "$debs/$name.part"; fail1 "download failed: $url"; }
    fi
    mv "$debs/$name.part" "$debs/$name"
done

# 2. Verify all of them before extracting anything.
if ! (cd "$debs" && sha256sum -c "$sums" >&2); then
    say "sha256 mismatch against the pin (see the FAILED lines above)"
    if [ -z "$deb_dir" ]; then
        # Drop mismatching downloads so a cached directory heals on the next run.
        (cd "$debs" && sha256sum -c "$sums" 2>/dev/null | sed -n 's/: FAILED$//p') |
            while IFS= read -r bad; do rm -f "$debs/$bad"; done
    fi
    fail1 "checksum verification failed; nothing was extracted"
fi

# 3. Extract.
mkdir -p "$root"
extract() { # <deb>
    x=$abs/.ar
    rm -rf "$x"
    mkdir -p "$x"
    (cd "$x" && ar x "$1") || fail1 "ar x failed on $(basename "$1")"
    member=
    for m in "$x"/data.tar*; do
        [ -f "$m" ] && member=$m
    done
    [ -n "$member" ] || fail1 "no data.tar member in $(basename "$1")"
    case $member in
        *.zst) need zstd; zstd -dc -q "$member" ;;
        *.xz) need xz; xz -dc "$member" ;;
        *.gz) need gzip; gzip -dc "$member" ;;
        *.tar) cat "$member" ;;
        *) fail1 "unknown data member $(basename "$member")" ;;
    esac | tar -C "$root" -xf - || fail1 "tar -x failed on $(basename "$1")"
    rm -rf "$x"
}
pins | grep '^deb ' | while read -r _ name _ _; do
    extract "$debs/$name"
    say "extracted $name"
done

# A usr-merged package puts modules in usr/lib/modules; depmod -b and
# vkms-vm-test.sh want lib/modules.
if [ ! -d "$root/lib/modules/$version" ] && [ -d "$root/usr/lib/modules/$version" ]; then
    mkdir -p "$root/lib/modules"
    mv "$root/usr/lib/modules/$version" "$root/lib/modules/$version"
fi
moddir=$root/lib/modules/$version
kernel=$root/boot/vmlinuz-$version
[ -f "$kernel" ] || fail1 "kernel image not found after extraction: boot/vmlinuz-$version"
[ -d "$moddir" ] || fail1 "module directory not found after extraction: lib/modules/$version"

# 4. Decompress modules in place, then regenerate modules.dep.
for ext in zst xz gz; do
    find "$moddir" -type f -name "*.ko.$ext" > "$abs/.compressed"
    [ -s "$abs/.compressed" ] || continue
    case $ext in zst) need zstd ;; xz) need xz ;; gz) need gzip ;; esac
    say "decompressing $(wc -l < "$abs/.compressed") .ko.$ext file(s)"
    while IFS= read -r f; do
        case $ext in
            zst) zstd -q -d -f --rm "$f" ;;
            xz) xz -q -d -f "$f" ;;
            gz) gzip -q -d -f "$f" ;;
        esac || fail1 "cannot decompress $f"
    done < "$abs/.compressed"
done
rm -f "$abs/.compressed"
left=$(find "$moddir" -type f \( -name '*.ko.zst' -o -name '*.ko.xz' -o -name '*.ko.gz' \) | sed -n 1p)
[ -z "$left" ] || fail1 "compressed module left after decompression: $left"

dep=$moddir/modules.dep
if command -v depmod >/dev/null 2>&1; then
    depmod -b "$root" "$version" || fail1 "depmod -b $root $version failed"
    [ -f "$dep" ] || fail1 "depmod wrote no modules.dep"
else
    [ -f "$dep" ] || fail2 "missing tool: depmod (and the packages carry no modules.dep to rewrite)"
    say "warning: depmod not found; rewriting the packaged modules.dep with sed"
    sed -e 's/\.ko\.zst/.ko/g' -e 's/\.ko\.xz/.ko/g' -e 's/\.ko\.gz/.ko/g' "$dep" > "$dep.new"
    mv "$dep.new" "$dep"
    # The binary indexes still name the compressed files; nothing may use them.
    rm -f "$moddir"/modules.*.bin
fi
! grep -qE '\.ko\.(zst|xz|gz)' "$dep" || fail1 "modules.dep still lists compressed modules"

vkms=$(sed -n 's|^\(kernel/.*/vkms\.ko\):.*|\1|p' "$dep" | sed -n 1p)
[ -n "$vkms" ] || fail1 "vkms.ko is not in the module set (no vkms entry in modules.dep)"
[ -f "$moddir/$vkms" ] || fail1 "modules.dep lists $vkms but the file is missing"
line=$(sed -n "s|^$vkms: *||p" "$dep" | sed -n 1p)
for d in $line; do
    [ -f "$moddir/$d" ] || fail1 "vkms dependency missing from the module set: $d"
done
# Every modinfo depends= name must be on vkms's modules.dep line or built in.
if command -v modinfo >/dev/null 2>&1; then
    depends=$(modinfo -F depends "$moddir/$vkms" 2>/dev/null || true)
    for n in $(printf '%s\n' "$depends" | tr ',' ' '); do
        found=0
        for d in $line; do
            b=${d##*/}
            b=${b%.ko}
            [ "$(printf '%s' "$b" | tr '-' '_')" = "$(printf '%s' "$n" | tr '-' '_')" ] && found=1
        done
        if [ "$found" -eq 0 ] && [ -f "$moddir/modules.builtin" ] &&
            grep -q "/$n\.ko\$" "$moddir/modules.builtin"; then
            found=1
        fi
        [ "$found" -eq 1 ] || fail1 "vkms depends on $n, which is neither on its modules.dep line nor built in"
    done
    say "vkms: $vkms, depends=${depends:-none}, modules.dep line: ${line:-empty}"
else
    say "warning: modinfo not found; skipped the depends= cross-check"
fi

# 5. Publish and print.
cp "$kernel" "$abs/bzImage.part" || fail1 "cannot copy the kernel image"
chmod 0644 "$abs/bzImage.part"
mv "$abs/bzImage.part" "$abs/bzImage"
mkdir -p "$abs/modules"
mv "$moddir" "$abs/modules/$version" || fail1 "cannot move the module tree"
rm -rf "$root"
out="VKMS_KERNEL=$abs/bzImage
VKMS_MODULES=$abs/modules/$version"
printf '%s\n' "$out"
if [ -n "${GITHUB_ENV:-}" ]; then
    printf '%s\n' "$out" >> "$GITHUB_ENV" || fail1 "cannot append to GITHUB_ENV"
fi
