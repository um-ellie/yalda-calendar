#!/bin/sh
set -eu

ROOT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd)
INSTALL_SCRIPT="${ROOT_DIR}/install.sh"
SUITE_SCRIPT="${ROOT_DIR}/tests/installer/suite.sh"

echo "==> Checking shellcheck -s sh..."
shellcheck -s sh "${INSTALL_SCRIPT}"

echo "==> Checking dash -n and bash -n..."
dash -n "${INSTALL_SCRIPT}"
bash -n "${INSTALL_SCRIPT}"

echo "==> Running local isolated test suite under dash..."
dash "${SUITE_SCRIPT}"

echo "==> Running local isolated test suite under bash..."
bash "${SUITE_SCRIPT}"

CONTAINER_CMD=""
if command -v docker >/dev/null 2>&1; then
    CONTAINER_CMD="docker"
elif command -v podman >/dev/null 2>&1; then
    CONTAINER_CMD="podman"
fi

if [ -n "${CONTAINER_CMD}" ]; then
    for distro in debian ubuntu fedora arch; do
        echo "==> Building and running container suite for ${distro}..."
        tag="yalda-installer-test-${distro}"
        "${CONTAINER_CMD}" build -f "${ROOT_DIR}/tests/installer/containers/Containerfile.${distro}" -t "${tag}" "${ROOT_DIR}"
        for sh_name in bash zsh fish; do
            echo "  -> Testing ${distro} with shell=${sh_name}..."
            "${CONTAINER_CMD}" run --rm -e TEST_SHELLS="${sh_name}" "${tag}"
        done
    done
else
    echo "==> Note: neither docker nor podman found; skipped container matrix."
fi

echo "==> All installer checks passed."
