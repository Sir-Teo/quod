#!/bin/sh
# The notebook is built together with the engine it needs.
set -eu
exec sh "$(dirname "$0")/../../scripts/build-web.sh"
