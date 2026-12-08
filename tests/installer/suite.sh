#!/bin/sh
set -eu

ROOT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd)
INSTALL_SCRIPT="${ROOT_DIR}/install.sh"

WORK_ROOT=$(mktemp -d "${TMPDIR:-/tmp}/yc-suite.XXXXXX")
trap 'rm -rf "${WORK_ROOT}"' EXIT

FIXTURES="${WORK_ROOT}/fixtures"
MOCK_BIN="${WORK_ROOT}/mockbin"
mkdir -p "${FIXTURES}/releases/download/v1.0.0" \
         "${FIXTURES}/releases/download/v1.1.0" \
         "${MOCK_BIN}"

# Build fake release archives v1.0.0 and v1.1.0
build_release() {
    ver="$1"
    stage="${WORK_ROOT}/stage-${ver}"
    mkdir -p "${stage}"
    cat > "${stage}/yalda-calendar" <<EOF
#!/bin/sh
echo "yalda-calendar ${ver#v}"
EOF
    cat > "${stage}/ycal" <<EOF
#!/bin/sh
echo "ycal ${ver#v}"
EOF
    chmod +x "${stage}/yalda-calendar" "${stage}/ycal"
    arch_name="yalda-calendar-${ver}-x86_64-unknown-linux-gnu.tar.gz"
    tar -czf "${FIXTURES}/releases/download/${ver}/${arch_name}" -C "${stage}" .
    (cd "${FIXTURES}/releases/download/${ver}" && sha256sum "${arch_name}" > SHA256SUMS)
}

build_release "v1.0.0"
build_release "v1.1.0"

# Mock curl serving from ${FIXTURES}
cat > "${MOCK_BIN}/curl" <<'EOF'
#!/bin/sh
# Minimal curl mock for offline installer tests
out=""
write_url=0
url=""
while [ "$#" -gt 0 ]; do
    case "$1" in
        -o) out="$2"; shift ;;
        -w) write_url=1; shift ;;
        --proto|--tlsv1.2) shift ;;
        -fsSL|-s|-S|-L|-f) ;;
        *) url="$1" ;;
    esac
    shift
done

rel="${url#https://github.com/um-ellie/yalda-calendar/}"
if [ "${rel}" = "releases/latest" ]; then
    tag="${YC_MOCK_LATEST:-v1.0.0}"
    if [ "${write_url}" -eq 1 ]; then
        printf 'https://github.com/um-ellie/yalda-calendar/releases/tag/%s' "${tag}"
    fi
    exit 0
fi

src="${YC_FIXTURES_DIR}/${rel}"
if [ ! -f "${src}" ]; then
    exit 22
fi
if [ -n "${out}" ] && [ "${out}" != "/dev/null" ]; then
    cp "${src}" "${out}"
else
    cat "${src}"
fi
EOF
chmod +x "${MOCK_BIN}/curl"

export YC_FIXTURES_DIR="${FIXTURES}"
export YC_MOCK_LATEST="v1.0.0"

pass() {
    printf '  PASS: %s\n' "$1"
}

fail() {
    printf '  FAIL: %s\n' "$1" >&2
    exit 1
}

new_sandbox() {
    name="$1"
    sb="${WORK_ROOT}/sb-${name}"
    rm -rf "${sb}"
    mkdir -p "${sb}/home/.local/bin" "${sb}/home/.local/share" "${sb}/home/.config"
    printf '%s' "${sb}"
}

run_inst() {
    sb="$1"
    shift
    env -i \
        HOME="${sb}/home" \
        USER="${USER:-testuser}" \
        PATH="${MOCK_BIN}:/usr/bin:/bin" \
        XDG_BIN_HOME="${sb}/home/.local/bin" \
        XDG_DATA_HOME="${sb}/home/.local/share" \
        XDG_CONFIG_HOME="${sb}/home/.config" \
        YC_FIXTURES_DIR="${FIXTURES}" \
        YC_MOCK_LATEST="${YC_MOCK_LATEST}" \
        NO_COLOR=1 \
        sh "${INSTALL_SCRIPT}" "$@"
}

echo "Running installer test suite..."

# 1. First install across bash, zsh (ZDOTDIR), and fish
for sh_name in ${TEST_SHELLS:-bash zsh fish}; do
    sb=$(new_sandbox "first-${sh_name}")
    case "${sh_name}" in
        bash)
            printf '# existing bashrc\n' > "${sb}/home/.bashrc"
            run_inst "${sb}" --yes --shell bash >/dev/null
            grep -Fq "# >>> yalda-calendar initialize >>>" "${sb}/home/.bashrc" || fail "bash PATH block missing"
            ls "${sb}/home/.bashrc.bak."* >/dev/null 2>&1 || fail "bash backup missing"
            ;;
        zsh)
            mkdir -p "${sb}/home/zdot"
            printf '# existing zshrc\n' > "${sb}/home/zdot/.zshrc"
            env -i HOME="${sb}/home" USER="${USER:-testuser}" PATH="${MOCK_BIN}:/usr/bin:/bin" \
                XDG_BIN_HOME="${sb}/home/.local/bin" XDG_DATA_HOME="${sb}/home/.local/share" \
                XDG_CONFIG_HOME="${sb}/home/.config" ZDOTDIR="${sb}/home/zdot" \
                YC_FIXTURES_DIR="${FIXTURES}" YC_MOCK_LATEST="v1.0.0" NO_COLOR=1 \
                sh "${INSTALL_SCRIPT}" --yes --shell zsh >/dev/null
            grep -Fq "# >>> yalda-calendar initialize >>>" "${sb}/home/zdot/.zshrc" || fail "zsh ZDOTDIR PATH block missing"
            ;;
        fish)
            run_inst "${sb}" --yes --shell fish >/dev/null
            grep -Fq "set -gx PATH \$PATH" "${sb}/home/.config/fish/conf.d/yalda-calendar.fish" || fail "fish conf.d missing"
            ;;
    esac
    [ -x "${sb}/home/.local/bin/yalda-calendar" ] || fail "${sh_name}: yalda-calendar not installed"
    [ -x "${sb}/home/.local/bin/ycal" ] || fail "${sh_name}: ycal not installed"
    [ -f "${sb}/home/.local/share/yalda-calendar/install-manifest.tsv" ] || fail "${sh_name}: manifest missing"
    pass "1. First install (${sh_name})"
done

# 2. Second install idempotency (no duplicate block)
sb=$(new_sandbox "idem")
printf '# initial\n' > "${sb}/home/.bashrc"
run_inst "${sb}" --yes --shell bash >/dev/null
run_inst "${sb}" --yes --shell bash >/dev/null
count=$(grep -c "# >>> yalda-calendar initialize >>>" "${sb}/home/.bashrc")
[ "${count}" -eq 1 ] || fail "2. Expected 1 PATH block, found ${count}"
pass "2. Second install idempotency (no duplicate block)"

# 3. Update reports old and new versions; downgrade refused without --version
sb=$(new_sandbox "update")
printf '# initial\n' > "${sb}/home/.bashrc"
YC_MOCK_LATEST="v1.0.0"
run_inst "${sb}" --yes --shell bash >/dev/null
YC_MOCK_LATEST="v1.1.0"
out=$(run_inst "${sb}" --yes --shell bash)
printf '%s' "${out}" | grep -Fq "v1.0.0" || fail "3. Update output missing old version"
printf '%s' "${out}" | grep -Fq "v1.1.0" || fail "3. Update output missing new version"
YC_MOCK_LATEST="v1.0.0"
if run_inst "${sb}" --yes --shell bash >/dev/null 2>&1; then
    fail "3. Expected downgrade without --version to fail"
fi
run_inst "${sb}" --yes --shell bash --version v1.0.0 >/dev/null
grep -Fq "VERSION	v1.0.0" "${sb}/home/.local/share/yalda-calendar/install-manifest.tsv" || fail "3. Explicit --version downgrade failed"
pass "3. Update reporting & downgrade protection"

# 4. --dry-run changes nothing
sb=$(new_sandbox "dryrun")
out=$(run_inst "${sb}" --dry-run --shell bash)
printf '%s' "${out}" | grep -Fq "Installation Plan" || fail "4. Dry-run missing plan"
[ ! -e "${sb}/home/.local/bin/yalda-calendar" ] || fail "4. Dry-run created binary"
[ ! -e "${sb}/home/.local/share/yalda-calendar/install-manifest.tsv" ] || fail "4. Dry-run created manifest"
pass "4. --dry-run changes nothing"

# 5. --no-modify-path
sb=$(new_sandbox "nomod")
printf '# untouched\n' > "${sb}/home/.bashrc"
run_inst "${sb}" --no-modify-path --shell bash >/dev/null
[ -x "${sb}/home/.local/bin/yalda-calendar" ] || fail "5. Binary not installed"
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "5. Shell file modified despite --no-modify-path"
pass "5. --no-modify-path"

# 6. No terminal and no --yes => no shell edit + printed instructions
sb=$(new_sandbox "notty")
printf '# untouched\n' > "${sb}/home/.bashrc"
if command -v setsid >/dev/null 2>&1; then
    out=$(setsid sh -c "HOME='${sb}/home' USER='${USER:-testuser}' PATH='${MOCK_BIN}:/usr/bin:/bin' XDG_BIN_HOME='${sb}/home/.local/bin' XDG_DATA_HOME='${sb}/home/.local/share' XDG_CONFIG_HOME='${sb}/home/.config' YC_FIXTURES_DIR='${FIXTURES}' YC_MOCK_LATEST='v1.0.0' NO_COLOR=1 sh '${INSTALL_SCRIPT}' --shell bash" </dev/null 2>&1)
    [ -x "${sb}/home/.local/bin/yalda-calendar" ] || fail "6. Binary not installed in no-tty mode"
    ! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "6. Shell file modified without tty or --yes"
    printf '%s' "${out}" | grep -Fq "Add this to" || fail "6. Manual instructions not printed"
    pass "6. No terminal & no --yes prints manual instructions"
else
    pass "6. Skipped (setsid unavailable)"
fi

# 7. PATH already set
sb=$(new_sandbox "pathset")
printf '# untouched\n' > "${sb}/home/.bashrc"
env -i HOME="${sb}/home" USER="${USER:-testuser}" PATH="${sb}/home/.local/bin:${MOCK_BIN}:/usr/bin:/bin" \
    XDG_BIN_HOME="${sb}/home/.local/bin" XDG_DATA_HOME="${sb}/home/.local/share" \
    XDG_CONFIG_HOME="${sb}/home/.config" YC_FIXTURES_DIR="${FIXTURES}" \
    YC_MOCK_LATEST="v1.0.0" NO_COLOR=1 sh "${INSTALL_SCRIPT}" --shell bash >/dev/null
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "7. Shell file edited when PATH already set"
pass "7. PATH already set skips shell edit"

# 8. ycal name conflict
sb=$(new_sandbox "conflict")
printf '#!/bin/sh\necho "custom ycal"\n' > "${sb}/home/.local/bin/ycal"
chmod +x "${sb}/home/.local/bin/ycal"
out=$(run_inst "${sb}" --yes --shell bash 2>&1)
[ -x "${sb}/home/.local/bin/yalda-calendar" ] || fail "8. yalda-calendar not installed on ycal conflict"
grep -Fq "custom ycal" "${sb}/home/.local/bin/ycal" || fail "8. Existing ycal was overwritten"
printf '%s' "${out}" | grep -Fq "alias ycal=" || fail "8. Alias guidance missing"
pass "8. ycal name conflict protection"

# 9. Unsupported architecture
sb=$(new_sandbox "arch")
cat > "${MOCK_BIN}/uname" <<'EOF'
#!/bin/sh
case "${1:-}" in
    -s) echo "Linux" ;;
    -m) echo "riscv64" ;;
    *) echo "Linux" ;;
esac
EOF
chmod +x "${MOCK_BIN}/uname"
if run_inst "${sb}" --yes --shell bash >/dev/null 2>&1; then
    rm -f "${MOCK_BIN}/uname"
    fail "9. Expected unsupported architecture to fail"
fi
rm -f "${MOCK_BIN}/uname"
[ ! -e "${sb}/home/.local/bin/yalda-calendar" ] || fail "9. Files created on unsupported arch"
pass "9. Unsupported architecture aborts cleanly"

# 10. Checksum mismatch aborts with nothing installed
sb=$(new_sandbox "badsha")
cp "${FIXTURES}/releases/download/v1.0.0/SHA256SUMS" "${WORK_ROOT}/SHA256SUMS.orig"
sed 's/^[0-9a-f]\{64\}/0000000000000000000000000000000000000000000000000000000000000000/' "${WORK_ROOT}/SHA256SUMS.orig" > "${FIXTURES}/releases/download/v1.0.0/SHA256SUMS"
if run_inst "${sb}" --yes --shell bash >/dev/null 2>&1; then
    mv "${WORK_ROOT}/SHA256SUMS.orig" "${FIXTURES}/releases/download/v1.0.0/SHA256SUMS"
    fail "10. Expected checksum mismatch to fail"
fi
mv "${WORK_ROOT}/SHA256SUMS.orig" "${FIXTURES}/releases/download/v1.0.0/SHA256SUMS"
[ ! -e "${sb}/home/.local/bin/yalda-calendar" ] || fail "10. Binary installed despite checksum mismatch"
pass "10. Checksum mismatch aborts with nothing installed"

# 11. Failure injection triggers full rollback
sb=$(new_sandbox "rollback")
printf '# original bashrc\n' > "${sb}/home/.bashrc"
mkdir -p "${sb}/home/.local/share/yalda-calendar"
chmod 500 "${sb}/home/.local/share/yalda-calendar"
if run_inst "${sb}" --yes --shell bash >/dev/null 2>&1; then
    chmod 700 "${sb}/home/.local/share/yalda-calendar"
    fail "11. Expected manifest write failure to fail"
fi
chmod 700 "${sb}/home/.local/share/yalda-calendar"
[ ! -e "${sb}/home/.local/bin/yalda-calendar" ] || fail "11. Binary not rolled back"
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "11. Shell edit not rolled back"
pass "11. Failure injection triggers full rollback"

# 12. --status
sb=$(new_sandbox "status")
printf '# initial\n' > "${sb}/home/.bashrc"
run_inst "${sb}" --yes --shell bash >/dev/null
out=$(run_inst "${sb}" --status)
printf '%s' "${out}" | grep -Fq "v1.0.0" || fail "12. --status missing version"
printf '%s' "${out}" | grep -Fq ".bashrc" || fail "12. --status missing edited shell file"
pass "12. --status reports manifest details"

# 13. --uninstall restores shell files verbatim (including symlink & CRLF) and preserves user data
sb=$(new_sandbox "uninstall")
printf '# line 1\r\n# line 2\r\n' > "${sb}/home/.bashrc.real"
chmod 0640 "${sb}/home/.bashrc.real"
ln -s "${sb}/home/.bashrc.real" "${sb}/home/.bashrc"
mkdir -p "${sb}/home/.config/yalda-calendar"
printf 'theme = "pastel"\n' > "${sb}/home/.config/yalda-calendar/settings.toml"
run_inst "${sb}" --yes --shell bash >/dev/null
run_inst "${sb}" --uninstall >/dev/null
[ ! -e "${sb}/home/.local/bin/yalda-calendar" ] || fail "13. Binary still present after uninstall"
[ ! -e "${sb}/home/.local/share/yalda-calendar/install-manifest.tsv" ] || fail "13. Manifest still present"
[ -L "${sb}/home/.bashrc" ] || fail "13. Symlink was broken"
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc.real" || fail "13. PATH block not removed"
grep -Fq "$(printf '# line 1\r')" "${sb}/home/.bashrc.real" || fail "13. CRLF not preserved"
[ -f "${sb}/home/.config/yalda-calendar/settings.toml" ] || fail "13. User settings deleted without --purge"
pass "13. --uninstall restores shell file & preserves user data"

# 14. --uninstall --purge requires explicit confirmation (--yes does not bypass)
sb=$(new_sandbox "purge")
mkdir -p "${sb}/home/.config/yalda-calendar"
printf 'theme = "pastel"\n' > "${sb}/home/.config/yalda-calendar/settings.toml"
run_inst "${sb}" --yes --shell bash >/dev/null
if command -v setsid >/dev/null 2>&1; then
    setsid sh -c "HOME='${sb}/home' USER='${USER:-testuser}' PATH='${MOCK_BIN}:/usr/bin:/bin' XDG_BIN_HOME='${sb}/home/.local/bin' XDG_DATA_HOME='${sb}/home/.local/share' XDG_CONFIG_HOME='${sb}/home/.config' YC_FIXTURES_DIR='${FIXTURES}' NO_COLOR=1 sh '${INSTALL_SCRIPT}' --uninstall --purge --yes" </dev/null >/dev/null 2>&1
    [ -f "${sb}/home/.config/yalda-calendar/settings.toml" ] || fail "14. --purge deleted data without tty confirmation"
    pass "14. --uninstall --purge refuses to bypass confirmation with --yes"
else
    pass "14. Skipped (setsid unavailable)"
fi

# 15. Refusing to run as root
sb=$(new_sandbox "root")
cat > "${MOCK_BIN}/id" <<'EOF'
#!/bin/sh
if [ "${1:-}" = "-u" ]; then
    echo "0"
    exit 0
fi
/usr/bin/id "$@"
EOF
chmod +x "${MOCK_BIN}/id"
if run_inst "${sb}" --yes --shell bash >/dev/null 2>&1; then
    rm -f "${MOCK_BIN}/id"
    fail "15. Expected root execution to be refused"
fi
rm -f "${MOCK_BIN}/id"
[ ! -e "${sb}/home/.local/bin/yalda-calendar" ] || fail "15. Files created when run as root"
pass "15. Refusing to run as root"

# 16. Prefers static musl archive when published
mkdir -p "${FIXTURES}/releases/download/v1.2.0"
stage_musl="${WORK_ROOT}/stage-musl"
mkdir -p "${stage_musl}"
printf '#!/bin/sh\necho "yalda-calendar 1.2.0"\n' > "${stage_musl}/yalda-calendar"
printf '#!/bin/sh\necho "ycal 1.2.0"\n' > "${stage_musl}/ycal"
chmod +x "${stage_musl}/yalda-calendar" "${stage_musl}/ycal"
tar -czf "${FIXTURES}/releases/download/v1.2.0/yalda-calendar-v1.2.0-x86_64-unknown-linux-musl.tar.gz" -C "${stage_musl}" .
(cd "${FIXTURES}/releases/download/v1.2.0" && sha256sum "yalda-calendar-v1.2.0-x86_64-unknown-linux-musl.tar.gz" > SHA256SUMS)
sb=$(new_sandbox "musl")
YC_MOCK_LATEST="v1.2.0"
out=$(run_inst "${sb}" --yes --shell bash)
YC_MOCK_LATEST="v1.0.0"
printf '%s' "${out}" | grep -Fq "x86_64-unknown-linux-musl" || fail "16. Expected musl target to be selected"
[ -x "${sb}/home/.local/bin/yalda-calendar" ] || fail "16. musl binary not installed"
pass "16. Prefers static musl archive when published"

echo "All 16 installer scenarios passed!"
