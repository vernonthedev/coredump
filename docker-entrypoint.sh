#!/bin/sh
set -eu

# Run pending migrations before serving. Laravel records every migration in the
# `migrations` table, so repeat runs (cold starts, redeploys) are no-ops.
if [ "${RUN_MIGRATIONS:-true}" = "true" ]; then
    /usr/local/bin/coredump migrate --force || echo "warning: migrate failed; starting anyway" >&2
fi

exec /usr/local/bin/coredump