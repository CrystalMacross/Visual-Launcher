#!/usr/bin/env bash
# Runs a command up to three times, with a pause in between. For builds that download from Maven Central, which
# now and then answers GitHub's runners with "429 Too Many Requests".
for attempt in 1 2 3; do
  "$@" && exit 0
  status=$?
  [ "$attempt" = 3 ] && exit "$status"
  echo "::warning::'$*' failed (attempt $attempt of 3), trying again in $((attempt * 60)) s"
  sleep $((attempt * 60))
done
