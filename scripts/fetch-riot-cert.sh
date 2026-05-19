#!/usr/bin/env bash
# Fetch Riot Games' published root certificate and stash it inside the lcu crate.
#
# The League Client's local API uses HTTPS with a self-signed cert. Rather than
# disabling cert verification, we trust the published root explicitly. This
# script downloads the PEM once; the bytes are then `include_bytes!()`'d into
# the lcu crate at compile time.
#
# Run from the repo root:
#   ./scripts/fetch-riot-cert.sh
#
# Idempotent. Safe to re-run.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CERT_URL="https://static.developer.riotgames.com/docs/lol/riotgames.pem"
DEST_DIR="${REPO_ROOT}/crates/lcu/assets"
DEST_FILE="${DEST_DIR}/riotgames.pem"

mkdir -p "${DEST_DIR}"

echo "Fetching Riot root cert..."
echo "  url:  ${CERT_URL}"
echo "  dest: ${DEST_FILE}"

if command -v curl >/dev/null 2>&1; then
    curl --fail --silent --show-error --location \
         --output "${DEST_FILE}" \
         "${CERT_URL}"
elif command -v wget >/dev/null 2>&1; then
    wget --quiet --output-document="${DEST_FILE}" "${CERT_URL}"
else
    echo "Need curl or wget on PATH." >&2
    exit 1
fi

# Sanity check: PEM should start with -----BEGIN CERTIFICATE-----
if ! head -n 1 "${DEST_FILE}" | grep -q "BEGIN CERTIFICATE"; then
    echo "ERROR: fetched file is not a PEM certificate." >&2
    head -n 5 "${DEST_FILE}" >&2
    exit 1
fi

BYTES=$(wc -c < "${DEST_FILE}" | tr -d ' ')
echo "OK — wrote ${BYTES} bytes."
