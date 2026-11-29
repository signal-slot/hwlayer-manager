# kvm-snapshot.sh

Saves one JPEG still frame from a NanoKVM into a path you choose. It exists
because the KVM MCP picture tool writes its JPEG outside `$TMPDIR`, where a
board-run agent cannot move it.

```sh
sh scripts/kvm-snapshot.sh [-t SECONDS] OUT.jpg
```

POSIX sh; needs `curl`, plus `openssl` only when logging in with a user and
password. Prints one line (`kvm-snapshot: wrote N bytes`) on success and one
line naming the reason on failure. `OUT.jpg` is written only on success
(temp file in `$TMPDIR`, then `mv`).

## Variables

Address and login come only from the environment. The script never prints
them, never writes them to a file and keeps them out of curl's argument list
(they go to curl as a config on stdin). Set them in the shell from the access
details the lease gives; do not put them in a file in the repository.

| Variable | Meaning |
|---|---|
| `HWL_KVM_URL` | Base URL of the KVM web interface (required). |
| `HWL_KVM_TOKEN` | A `nano-kvm-token` value; skips login (optional). |
| `HWL_KVM_USER`, `HWL_KVM_PASSWORD` | Login; set both or neither (optional). |
| `HWL_KVM_TIMEOUT` | Seconds per request, default 10; `-t` overrides. |
| `HWL_KVM_INSECURE` | `1` adds `curl -k` for a self-signed https KVM. |

With none of token, user or password set, no credential is sent (works only if
the KVM has authentication disabled).

## Exit codes

| Code | Reason |
|---|---|
| 0 | Frame saved. |
| 2 | Usage error or missing/inconsistent variable. |
| 3 | HTTP error (login or stream, curl `-f`, e.g. 401). |
| 4 | Timeout, or timeout mid-frame. |
| 5 | Body is not a JPEG (no `FF D8`) or the frame is truncated (no `FF D9`). |
| 6 | Other curl failure, login returned no token, openssl missing. |

## Endpoint and auth flow used

Read from community sources, not official Sipeed documentation, so firmware
may differ (status: read from source, not observed on a device by this item):

- No still-frame or snapshot endpoint is documented. The device serves
  `GET /api/stream/mjpeg` (`multipart/x-mixed-replace`). The script reads at
  most 2 MB of it and cuts the first `FF D8` .. `FF D9` JPEG out of the body.
  A frame larger than 2 MB would be reported as truncated. The device must be
  in MJPEG mode. Sources: `API_REFERENCE.md` of `scgreenhalgh/nanokvm-mcp`,
  and `sipeed/NanoKVM` issue 90 (its ffmpeg one-liner reads the same stream).
- Auth: every endpoint except login needs the cookie `nano-kvm-token`. Login is
  `POST /api/auth/login` with JSON `{"username":..., "password":...}`; the
  password is encrypted as the web UI does: AES-256-CBC, key derived by
  `openssl enc -aes-256-cbc -a -salt -md md5 -pass pass:nanokvm-sipeed-2024`
  (the fixed key published in issue 90, the one recipe in the sources that is
  given as shell), and username and password are URL-encoded inside the JSON.
  The token is read from `data.token` of the response (issue 90). The
  API reference shows the cookie being set instead, with no `data` field; if
  your firmware does that, take the cookie value and pass it as
  `HWL_KVM_TOKEN`. The script does not follow `Set-Cookie`.
- An unauthenticated stream request returned HTTP 401 on another board's KVM
  (see `docs/stm32mp257-kvm-404-analysis.md`), so credentials are expected.

If a KVM turns out not to serve `/api/stream/mjpeg` or to use another login,
the script exits 3 or 6 with a one-line reason; record that in the board
report instead of retrying with other addresses.

## Use from a board run

```sh
sh scripts/kvm-snapshot.sh "$TMPDIR/hold-a2.jpg" || echo "picture failed"
python3 -I scripts/camera-check.py ...   # judge it; see camera-check-README.md
```

`picture-hook.sh` or an agent can replace the KVM MCP picture call with this
script, taking the shot at least 20 s into the hold, then pass the file to
`camera-check.py`. This item does not change `picture-hook.sh`; wiring it in
is a separate change. A failed snapshot is a missing picture, not a PASS.

## Test

`sh scripts/kvm-snapshot.test.sh` puts a mock `curl` first on `PATH`; it needs
no device or network. It covers success, a missing variable, HTTP error,
timeout, a non-JPEG body, MJPEG first-frame extraction, the login flow (when
`openssl` exists) and that no address or token is printed.
