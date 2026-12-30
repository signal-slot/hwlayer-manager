#!/bin/sh
# Wrapper for --conditions: only pin and restore need root (sysfs governor file).
# The bench and the sampler stay the session user.
here=$(cd "$(dirname "$0")" && pwd) || exit 2
case ${1:-} in
    pin | restore) exec sudo -n sh "$here/precompose-board-conditions.sh" "$@" ;;
    *) exec sh "$here/precompose-board-conditions.sh" "$@" ;;
esac
