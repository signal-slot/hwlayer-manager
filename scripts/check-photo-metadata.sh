#!/bin/sh
# check-photo-metadata.sh - wrapper; see check-photo-metadata-README.md.
# With no argument checks docs/ of the repository.
d=$(cd "$(dirname "$0")" && pwd)
if [ "$#" -eq 0 ]; then
    set -- "$d/../docs"
fi
exec python3 -I "$d/check-photo-metadata.py" "$@"
