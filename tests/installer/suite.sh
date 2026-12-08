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
    mkdir -p "${stage}/man"
    cp "${ROOT_DIR}/man/ycal.1" "${stage}/man/ycal.1"
    cp "${ROOT_DIR}/man/yalda-calendar.1" "${stage}/man/yalda-calendar.1"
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
    printf '%s' "${out}" | grep -Fq "no terminal is available to ask you, and --yes was not given" || fail "6. Skip reason not printed"
    printf '%s' "${out}" | grep -Fq "# >>> yalda-calendar initialize >>>" || fail "6. Manual marker block not printed"
    printf '%s' "${out}" | grep -Fq -- "--setup-path" || fail "6. --setup-path hint not printed"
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

# 17. Pseudo-terminal (real /dev/tty rw) with consent granted ('y') and declined ('n')
if command -v python3 >/dev/null 2>&1; then
    run_in_pty() {
        pty_sb="$1"
        pty_ans="$2"
        python3 - "${INSTALL_SCRIPT}" "${pty_sb}" "${MOCK_BIN}" "${FIXTURES}" "${pty_ans}" <<'PYEOF'
import fcntl, os, pty, select, subprocess, sys, termios, time

install_script, sb, mock_bin, fixtures, ans = sys.argv[1:6]
master, slave = pty.openpty()
env = {
    "HOME": f"{sb}/home",
    "USER": os.environ.get("USER", "testuser"),
    "PATH": f"{mock_bin}:/usr/bin:/bin",
    "XDG_BIN_HOME": f"{sb}/home/.local/bin",
    "XDG_DATA_HOME": f"{sb}/home/.local/share",
    "XDG_CONFIG_HOME": f"{sb}/home/.config",
    "YC_FIXTURES_DIR": fixtures,
    "YC_MOCK_LATEST": "v1.0.0",
    "NO_COLOR": "1",
}
def setup_tty():
    os.setsid()
    fcntl.ioctl(slave, termios.TIOCSCTTY, 0)

proc = subprocess.Popen(
    ["sh", install_script, "--shell", "bash"],
    stdin=slave, stdout=slave, stderr=slave,
    env=env, preexec_fn=setup_tty, close_fds=True,
)
os.close(slave)
buf = bytearray()
sent = False
deadline = time.time() + 15
while time.time() < deadline:
    r, _, _ = select.select([master], [], [], 0.2)
    if r:
        try:
            chunk = os.read(master, 4096)
        except OSError:
            break
        if not chunk:
            break
        buf.extend(chunk)
        if not sent and b"[y/N]" in buf:
            os.write(master, (ans + "\n").encode())
            sent = True
    elif proc.poll() is not None:
        break
proc.wait(timeout=5)
os.close(master)
sys.stdout.write(buf.decode("utf-8", errors="replace"))
sys.exit(proc.returncode)
PYEOF
    }

    sb=$(new_sandbox "pty-yes")
    printf '# pty yes\n' > "${sb}/home/.bashrc"
    out=$(run_in_pty "${sb}" "y")
    grep -Fq "# >>> yalda-calendar initialize >>>" "${sb}/home/.bashrc" || fail "17a. Expected .bashrc edit on PTY 'y'"
    printf '%s' "${out}" | grep -Fq "PATH outcome: verified" || fail "17a. Expected verified outcome on PTY 'y'"
    pass "17a. Pseudo-terminal consent granted ('y') edits and verifies"

    sb=$(new_sandbox "pty-no")
    printf '# pty no\n' > "${sb}/home/.bashrc"
    out=$(run_in_pty "${sb}" "n")
    [ -x "${sb}/home/.local/bin/yalda-calendar" ] || fail "17b. Binary not installed on PTY 'n'"
    ! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "17b. .bashrc modified despite PTY 'n'"
    ! printf '%s' "${out}" | grep -Fq "PATH outcome: verified" || fail "17b. False PATH success claim on PTY 'n'"
    printf '%s' "${out}" | grep -Fq -- "--setup-path" || fail "17b. Missing --setup-path hint on PTY 'n'"
    pass "17b. Pseudo-terminal consent declined ('n') leaves shell untouched"
else
    pass "17. Skipped (python3 unavailable)"
fi

# 18. No controlling terminal with --yes => explains skip, edits, syntax checks, verifies
sb=$(new_sandbox "notty-yes")
printf '# notty yes\n' > "${sb}/home/.bashrc"
if command -v setsid >/dev/null 2>&1; then
    out=$(setsid sh -c "HOME='${sb}/home' USER='${USER:-testuser}' PATH='${MOCK_BIN}:/usr/bin:/bin' XDG_BIN_HOME='${sb}/home/.local/bin' XDG_DATA_HOME='${sb}/home/.local/share' XDG_CONFIG_HOME='${sb}/home/.config' YC_FIXTURES_DIR='${FIXTURES}' YC_MOCK_LATEST='v1.0.0' NO_COLOR=1 sh '${INSTALL_SCRIPT}' --yes --shell bash" </dev/null 2>&1)
    grep -Fq "# >>> yalda-calendar initialize >>>" "${sb}/home/.bashrc" || fail "18. .bashrc not edited with --yes"
    printf '%s' "${out}" | grep -Fq "Skipping confirmation because --yes was given" || fail "18. Missing skip explanation"
    printf '%s' "${out}" | grep -Fq "PATH outcome: verified" || fail "18. Expected verified outcome"
    pass "18. No controlling terminal with --yes edits, syntax-checks, and verifies"
else
    pass "18. Skipped (setsid unavailable)"
fi

# 19. System/login setup already adds ~/.local/bin => no edit
sb=$(new_sandbox "login-adds-bin")
cat > "${sb}/home/.profile" <<'EOF'
if [ -d "$HOME/.local/bin" ]; then
    PATH="$HOME/.local/bin:$PATH"
fi
EOF
printf '# untouched bashrc\n' > "${sb}/home/.bashrc"
out=$(run_inst "${sb}" --yes --shell bash)
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "19. .bashrc edited even though fresh session already finds binary"
printf '%s' "${out}" | grep -Fq "fresh bash session already finds yalda-calendar" || fail "19. Missing fresh-session notice"
pass "19. Login setup already adding ~/.local/bin skips shell edit"

# 20. Broken syntax after edit => backup restored, manifest omits EDITED_SHELL, failed and rolled back
sb=$(new_sandbox "broken-syntax")
printf '# existing valid line\nif (\n' > "${sb}/home/.bashrc"
out=$(run_inst "${sb}" --yes --shell bash 2>&1)
printf '%s' "${out}" | grep -Fq "PATH outcome: failed and rolled back" || fail "20. Missing 'failed and rolled back' outcome"
! printf '%s' "${out}" | grep -Fq "PATH outcome: verified" || fail "20. False PATH success claim after syntax failure"
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "20. Broken edit was not rolled back"
grep -Fq "if (" "${sb}/home/.bashrc" || fail "20. Original file content not restored"
! grep -Fq "EDITED_SHELL" "${sb}/home/.local/share/yalda-calendar/install-manifest.tsv" || fail "20. Manifest recorded rolled-back shell edit"
pass "20. Broken syntax triggers automatic backup restore and 'failed and rolled back'"

# 21. Target shell not installed => edited but not verified (no PATH success claim)
sb=$(new_sandbox "missing-shell")
out=$(run_inst "${sb}" --yes --shell nosuchshell 2>&1)
grep -Fq "# >>> yalda-calendar initialize >>>" "${sb}/home/.profile" || fail "21. Expected .profile edit"
printf '%s' "${out}" | grep -Fq "PATH outcome: edited but not verified" || fail "21. Expected 'edited but not verified'"
! printf '%s' "${out}" | grep -Fq "PATH outcome: verified" || fail "21. False PATH success claim for missing shell"
pass "21. Uninstalled target shell reports 'edited but not verified'"

# 22. --setup-path on existing installation (with --dry-run, --yes, --shell) and missing manifest
sb=$(new_sandbox "setup-path")
if run_inst "${sb}" --setup-path --yes --shell bash >/dev/null 2>&1; then
    fail "22. Expected --setup-path without manifest to fail"
fi
printf '# setup-path test\n' > "${sb}/home/.bashrc"
run_inst "${sb}" --no-modify-path --shell bash >/dev/null
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "22. Initial --no-modify-path edited .bashrc"
out_dry=$(run_inst "${sb}" --setup-path --dry-run --shell bash)
printf '%s' "${out_dry}" | grep -Fq "PATH Setup Plan (--setup-path)" || fail "22. --setup-path --dry-run missing plan"
! grep -Fq "yalda-calendar" "${sb}/home/.bashrc" || fail "22. --setup-path --dry-run modified .bashrc"
out_apply=$(run_inst "${sb}" --setup-path --yes --shell bash)
grep -Fq "# >>> yalda-calendar initialize >>>" "${sb}/home/.bashrc" || fail "22. --setup-path did not update .bashrc"
printf '%s' "${out_apply}" | grep -Fq "PATH outcome: verified" || fail "22. --setup-path did not verify"
pass "22. --setup-path configures PATH from existing manifest"

# 23. --dry-run plan checks, --help piped format, export line, and unindented manual block
out_help=$(sh "${INSTALL_SCRIPT}" --help)
printf '%s' "${out_help}" | grep -Fq "curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- [OPTIONS]" || fail "23. --help missing 'curl -fsSL ... | sh -s --' form"
printf '%s' "${out_help}" | grep -Fq "Download first, read it, then run it with sh install.sh <options>" || fail "23. --help missing download-first guidance"

sb=$(new_sandbox "guidance")
printf '# guidance\n' > "${sb}/home/.bashrc"
out_plan=$(run_inst "${sb}" --dry-run --shell bash)
printf '%s' "${out_plan}" | grep -Fq "fresh bash session (~10s timeout)" || fail "23. --dry-run missing fresh-session check in plan"
printf '%s' "${out_plan}" | grep -Fq "bash syntax" || fail "23. --dry-run missing syntax check in plan"

out_manual=$(run_inst "${sb}" --no-modify-path --shell bash)
printf '%s' "${out_manual}" | grep -Fq "export PATH=\"\$PATH:${sb}/home/.local/bin\"" || fail "23. Missing exact export line"
printf '%s' "${out_manual}" | grep -Fq "already open does not pick up" || fail "23. Missing already-open terminal explanation"
printf '%s' "${out_manual}" | grep -Fq '^# >>> yalda-calendar initialize >>>' || printf '%s\n' "${out_manual}" | grep -Fqx '# >>> yalda-calendar initialize >>>' || fail "23. Manual block has extra leading spaces"
printf '%s\n' "${out_manual}" | grep -Fqx 'case ":$PATH:" in' || fail "23. Manual block case line has extra leading spaces"
pass "23. --help, --dry-run checks, export line, and unindented manual block verified"

# 24. Man pages installed to ~/.local/share/man/man1, man resolves both, and --uninstall removes them
sb=$(new_sandbox "manpages")
printf '# man\n' > "${sb}/home/.bashrc"
out_man_dry=$(run_inst "${sb}" --dry-run --shell bash)
printf '%s' "${out_man_dry}" | grep -Fq "${sb}/home/.local/share/man/man1/ycal.1" || fail "24. --dry-run missing ycal.1"
printf '%s' "${out_man_dry}" | grep -Fq "${sb}/home/.local/share/man/man1/yalda-calendar.1" || fail "24. --dry-run missing yalda-calendar.1"

run_inst "${sb}" --no-modify-path --shell bash >/dev/null
[ -f "${sb}/home/.local/share/man/man1/ycal.1" ] || fail "24. ycal.1 not installed"
[ -f "${sb}/home/.local/share/man/man1/yalda-calendar.1" ] || fail "24. yalda-calendar.1 not installed"
if command -v man >/dev/null 2>&1 && command -v col >/dev/null 2>&1 && ! grep -q "unminimize" "$(command -v man)" 2>/dev/null; then
    man_ycal=$(MAN_DISABLE_SECCOMP=1 MANWIDTH=120 MANPAGER=cat PAGER=cat GROFF_NO_SGR=1 man -M "${sb}/home/.local/share/man" ycal) || fail "24. man ycal exited non-zero"
    man_yc=$(MAN_DISABLE_SECCOMP=1 MANWIDTH=120 MANPAGER=cat PAGER=cat GROFF_NO_SGR=1 man -M "${sb}/home/.local/share/man" yalda-calendar) || fail "24. man yalda-calendar exited non-zero"
    [ -n "${man_ycal}" ] || fail "24. man ycal produced empty output"
    [ "${man_ycal}" = "${man_yc}" ] || fail "24. man ycal and man yalda-calendar differ"
    printf '%s' "${man_ycal}" | grep -Fq "dual Gregorian and Jalali" || fail "24. man ycal missing expected content"
fi
run_inst "${sb}" --uninstall --yes >/dev/null
[ ! -e "${sb}/home/.local/share/man/man1/ycal.1" ] || fail "24. ycal.1 left after uninstall"
[ ! -e "${sb}/home/.local/share/man/man1/yalda-calendar.1" ] || fail "24. yalda-calendar.1 left after uninstall"
pass "24. Man pages installed, resolved via man, and removed on --uninstall"

# 25. Security hardening: reject malformed --version, unsafe XDG_BIN_HOME, and file:// YC_BASE_URL
sb=$(new_sandbox "sec-hardening")
printf '# sec\n' > "${sb}/home/.bashrc"
if run_inst "${sb}" --dry-run --version "../../bad" >/dev/null 2>&1; then
    fail "25a. Malformed --version should have failed"
fi
if env -i PATH="${MOCK_BIN}:${PATH}" HOME="${sb}/home" XDG_BIN_HOME='/tmp/$(id)' YC_FIXTURES="${FIXTURES}" sh "${INSTALL_SCRIPT}" --yes --shell bash >/dev/null 2>&1; then
    fail "25b. Unsafe XDG_BIN_HOME should have been rejected"
fi
if env -i PATH="${MOCK_BIN}:${PATH}" HOME="${sb}/home" YC_BASE_URL="file:///etc/passwd" sh "${INSTALL_SCRIPT}" --dry-run >/dev/null 2>&1; then
    fail "25c. file:// YC_BASE_URL should have been rejected"
fi
pass "25. Rejects malformed --version, unsafe XDG_BIN_HOME, and file:// YC_BASE_URL"

# 26. INS-01: --uninstall must not glob-expand or delete files outside install dirs
sb=$(new_sandbox "uninstall-glob")
mkdir -p "${sb}/home/.local/share/yalda-calendar" "${sb}/victims"
touch "${sb}/victims/keep1.txt" "${sb}/victims/keep2.txt" "${sb}/outside.txt"
printf "VERSION\tv1.1.0\nCREATED_FILE\t%s/victims/*\nCREATED_FILE\t%s/outside.txt\n" "${sb}" "${sb}" > "${sb}/home/.local/share/yalda-calendar/install-manifest.tsv"
run_inst "${sb}" --uninstall --yes >/dev/null 2>&1
[ -f "${sb}/victims/keep1.txt" ] || fail "26a. Wildcard manifest entry deleted keep1.txt"
[ -f "${sb}/victims/keep2.txt" ] || fail "26b. Wildcard manifest entry deleted keep2.txt"
[ -f "${sb}/outside.txt" ] || fail "26c. Out-of-scope manifest entry deleted outside.txt"
pass "26. --uninstall blocks wildcard and out-of-scope manifest paths"

# 27. INS-02: YC_BASE_URL=http://... must be rejected (strict HTTPS-only)
sb=$(new_sandbox "http-reject")
if env -i PATH="${MOCK_BIN}:${PATH}" HOME="${sb}/home" YC_BASE_URL="http://example.com" sh "${INSTALL_SCRIPT}" --dry-run >/dev/null 2>&1; then
    fail "27. http:// YC_BASE_URL should have been rejected"
fi
pass "27. Rejects http:// YC_BASE_URL"

# 28. INS-03: XDG_BIN_HOME containing single quote or glob chars must be rejected
sb=$(new_sandbox "unsafe-quote-bin")
printf '# sec\n' > "${sb}/home/.bashrc"
if env -i PATH="${MOCK_BIN}:${PATH}" HOME="${sb}/home" XDG_BIN_HOME="/tmp/o'reilly/bin" YC_FIXTURES="${FIXTURES}" sh "${INSTALL_SCRIPT}" --yes --shell bash >/dev/null 2>&1; then
    fail "28. Single-quote XDG_BIN_HOME should have been rejected"
fi
pass "28. Rejects single-quote XDG_BIN_HOME"

echo "All 28 installer scenarios passed!"
