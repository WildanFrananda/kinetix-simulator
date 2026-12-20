#!/bin/sh
set -eu

cd "$(dirname "$0")/.."

failed=0

for file in $(find src tests -type f -name '*.rs' | sort); do
  if grep -nE '(^|[^:])//|/\*' "$file" >/dev/null 2>&1; then
    echo "HOUSE_STYLE_ERROR: comment found in $file" >&2
    grep -nE '(^|[^:])//|/\*' "$file" >&2
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  exit 1
fi

echo "House style check passed."
