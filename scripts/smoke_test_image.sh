#!/usr/bin/env bash
# Smoke-test the helper image: test_api starts (so every shared library
# it links, OpenSSL included, resolves in the distroless runtime) and the
# image runs as the distroless nonroot user.
#
# Usage: scripts/smoke_test_image.sh <image>
set -euo pipefail

image="${1:?usage: $0 <image>}"

# Without a key, test_api must start, refuse to run and exit 1, both as the
# default command and by name. A missing shared library would exit 127 from the
# dynamic loader instead.
expect_missing_key() {
  local output status=0
  output="$(docker run --rm "${image}" "$@" 2>&1)" || status=$?
  if [[ "${status}" -ne 1 ]] || ! grep -q "ANTHROPIC_API_KEY not set" <<< "${output}"; then
    echo "${*:-The default command} exited ${status}, expected 1 with a missing-key message:" >&2
    echo "${output}" >&2
    exit 1
  fi
}
expect_missing_key
expect_missing_key test_api

image_user="$(docker image inspect --format '{{ .Config.User }}' "${image}")"
if [[ "${image_user}" != "65532:65532" ]]; then
  echo "Image runs as '${image_user}', expected the distroless nonroot user 65532:65532" >&2
  exit 1
fi

echo "Smoke test passed for ${image}"
