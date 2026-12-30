#!/bin/sh
# Set A only: the runner runs under sudo so that it can write the governor;
# the bench itself runs as the session user (uid 1000).
exec setpriv --reuid=1000 --regid=1000 --init-groups "$(dirname "$0")/drm-harness" "$@"
