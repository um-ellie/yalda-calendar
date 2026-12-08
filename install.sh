#!/bin/sh
# Per-user installer for Yalda Calendar (um-ellie/yalda-calendar).
# All logic lives in functions and main is invoked on the very last line
# so a partially downloaded script never executes partially.

yc_init_colors() {
    YC_C_RESET=""
    YC_C_BOLD=""
    YC_C_GREEN=""
    YC_C_YELLOW=""
    YC_C_RED=""
    YC_C_CYAN=""

    if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
        YC_ESC=$(printf '\033')
        YC_C_RESET="${YC_ESC}[0m"
        YC_C_BOLD="${YC_ESC}[1m"
        YC_C_GREEN="${YC_ESC}[32m"
        YC_C_YELLOW="${YC_ESC}[33m"
        YC_C_RED="${YC_ESC}[31m"
        YC_C_CYAN="${YC_ESC}[36m"
    fi
}

yc_info() {
    printf '%s==>%s %s\n' "${YC_C_CYAN}${YC_C_BOLD}" "${YC_C_RESET}" "$1"
}

yc_note() {
    printf '    %s\n' "$1"
}

yc_ok() {
    printf '%s[ok]%s %s\n' "${YC_C_GREEN}${YC_C_BOLD}" "${YC_C_RESET}" "$1"
}

yc_warn() {
    printf '%s[note]%s %s\n' "${YC_C_YELLOW}${YC_C_BOLD}" "${YC_C_RESET}" "$1" >&2
}

yc_err() {
    printf '%s[error]%s %s\n' "${YC_C_RED}${YC_C_BOLD}" "${YC_C_RESET}" "$1" >&2
}

yc_cleanup_tmp() {
    if [ -n "${YC_TMP_DIR:-}" ] && [ -d "${YC_TMP_DIR}" ]; then
        rm -rf "${YC_TMP_DIR}"
    fi
}

yc_record_rollback() {
    if [ -n "${YC_ROLLBACK_FILE:-}" ]; then
        printf '%s\t%s\t%s\n' "$1" "$2" "${3:-}" >> "${YC_ROLLBACK_FILE}"
    fi
}

yc_run_rollback() {
    if [ -z "${YC_ROLLBACK_FILE:-}" ] || [ ! -f "${YC_ROLLBACK_FILE}" ]; then
        return 0
    fi
    YC_REVERTED=0
    # Replay in reverse order using awk
    YC_REV_LINES=$(awk '{ a[NR]=$0 } END { for (i=NR; i>=1; i--) print a[i] }' "${YC_ROLLBACK_FILE}")
    YC_OLD_IFS=$IFS
    IFS='
'
    set -f
    for YC_LINE in ${YC_REV_LINES}; do
        YC_KIND=$(printf '%s' "${YC_LINE}" | awk -F '\t' '{print $1}')
        YC_ARG1=$(printf '%s' "${YC_LINE}" | awk -F '\t' '{print $2}')
        YC_ARG2=$(printf '%s' "${YC_LINE}" | awk -F '\t' '{print $3}')
        case "${YC_KIND}" in
            RM_FILE)
                if [ -e "${YC_ARG1}" ] || [ -L "${YC_ARG1}" ]; then
                    rm -f "${YC_ARG1}"
                    yc_warn "Reverted: removed ${YC_ARG1}"
                    YC_REVERTED=1
                fi
                ;;
            RESTORE_FILE)
                if [ -f "${YC_ARG2}" ]; then
                    cat "${YC_ARG2}" > "${YC_ARG1}"
                    rm -f "${YC_ARG2}"
                    yc_warn "Reverted: restored ${YC_ARG1} from backup"
                    YC_REVERTED=1
                fi
                ;;
            RM_BACKUP)
                if [ -f "${YC_ARG1}" ]; then
                    rm -f "${YC_ARG1}"
                fi
                ;;
            RM_DIR)
                if [ -d "${YC_ARG1}" ]; then
                    rmdir "${YC_ARG1}" 2>/dev/null || true
                fi
                ;;
        esac
    done
    set +f
    IFS=$YC_OLD_IFS
    if [ "${YC_REVERTED}" -eq 0 ]; then
        yc_note "No files had been changed before the error."
    fi
}

yc_fail() {
    yc_err "$1"
    if [ "${YC_ROLLBACK_ARMED:-0}" -eq 1 ]; then
        yc_warn "Rolling back partial changes..."
        yc_run_rollback
    fi
    yc_cleanup_tmp
    exit 1
}

yc_usage() {
    cat <<'EOF'
Yalda Calendar Per-User Installer

Installs yalda-calendar and ycal into your user binary directory without
root privileges. Shows a complete plan before changing anything and asks
before editing any shell startup file.

Usage:
  curl -fsSL https://github.com/um-ellie/yalda-calendar/releases/latest/download/install.sh | sh -s -- [OPTIONS]
  sh install.sh [OPTIONS]

Safer alternative:
  Download first, read it, then run it with sh install.sh <options>
  (interactive prompts use your terminal via /dev/tty).

Options:
  --dry-run           Show the full plan (including checks) without changing files
  --yes               Accept shell startup file edits without prompting
  --no-modify-path    Do not edit any shell startup file
  --setup-path        Configure PATH only for an existing installation
                      (reads install manifest; works with --yes, --dry-run, --shell)
  --version <tag>     Install a specific release tag (e.g. v1.0.0)
  --shell <name>      Override detected login shell (bash, zsh, fish, sh)
  --status            Show installed version, paths, and shell edits
  --uninstall         Remove installed binaries, PATH block, and manifest
  --purge             With --uninstall, also remove user settings and data
                      (requires explicit confirmation; --yes does not skip)
  --help              Show this help message and exit
EOF
}

yc_parse_args() {
    YC_DRY_RUN=0
    YC_YES=0
    YC_NO_MODIFY_PATH=0
    YC_REQ_VERSION=""
    YC_SHELL_OVERRIDE=""
    YC_MODE="install"
    YC_PURGE=0
    YC_PATH_OUTCOME=""
    YC_PATH_REASON=""
    YC_TTY_AVAILABLE=0
    YC_SKIP_CONSENT_REASON=""
    YC_FRESH_FOUND=0
    YC_SETUP_PATH_ONLY=0
    YC_DID_EDIT_SHELL=0
    YC_EDITED_SHELL_TARGET=""
    YC_EDITED_SHELL_BACKUP=""
    YC_EDITED_SHELL_CREATED=0

    while [ "$#" -gt 0 ]; do
        case "$1" in
            --dry-run)
                YC_DRY_RUN=1
                ;;
            --yes)
                YC_YES=1
                ;;
            --no-modify-path)
                YC_NO_MODIFY_PATH=1
                ;;
            --setup-path)
                YC_MODE="setup-path"
                YC_SETUP_PATH_ONLY=1
                ;;
            --version)
                shift
                if [ "$#" -eq 0 ] || [ -z "$1" ]; then
                    yc_fail "Option --version requires a release tag (e.g. v1.0.0)."
                fi
                YC_REQ_VERSION="$1"
                ;;
            --version=*)
                YC_REQ_VERSION="${1#--version=}"
                if [ -z "${YC_REQ_VERSION}" ]; then
                    yc_fail "Option --version requires a release tag (e.g. v1.0.0)."
                fi
                ;;
            --shell)
                shift
                if [ "$#" -eq 0 ] || [ -z "$1" ]; then
                    yc_fail "Option --shell requires a shell name (bash, zsh, fish, sh)."
                fi
                YC_SHELL_OVERRIDE="$1"
                ;;
            --shell=*)
                YC_SHELL_OVERRIDE="${1#--shell=}"
                if [ -z "${YC_SHELL_OVERRIDE}" ]; then
                    yc_fail "Option --shell requires a shell name (bash, zsh, fish, sh)."
                fi
                ;;
            --status)
                YC_MODE="status"
                ;;
            --uninstall)
                YC_MODE="uninstall"
                ;;
            --purge)
                YC_PURGE=1
                ;;
            --help|-h)
                yc_usage
                exit 0
                ;;
            *)
                yc_fail "Unknown option: $1. Run with --help to see valid options."
                ;;
        esac
        shift
    done

    if [ "${YC_PURGE}" -eq 1 ] && [ "${YC_MODE}" != "uninstall" ]; then
        yc_fail "Option --purge can only be used together with --uninstall."
    fi
}

yc_check_env() {
    YC_UID=$(id -u)
    if [ "${YC_UID}" -eq 0 ]; then
        yc_fail "Refusing to run as root. Yalda Calendar installs per-user without sudo or root."
    fi

    if [ -z "${HOME:-}" ] || [ ! -d "${HOME}" ] || [ ! -w "${HOME}" ]; then
        yc_fail "HOME is unset or not writable. Set HOME to a writable user directory and retry."
    fi

    YC_BIN_DIR="${XDG_BIN_HOME:-${HOME}/.local/bin}"
    YC_DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"
    YC_MAN_DIR="${YC_DATA_HOME}/man/man1"
    YC_CONFIG_HOME="${XDG_CONFIG_HOME:-${HOME}/.config}"
    YC_MANIFEST_DIR="${YC_DATA_HOME}/yalda-calendar"
    YC_MANIFEST_FILE="${YC_MANIFEST_DIR}/install-manifest.tsv"
    YC_REPO_URL="${YC_BASE_URL:-https://github.com/um-ellie/yalda-calendar}"
    YC_INSTALL_MAN=0
}

yc_detect_platform() {
    YC_OS=$(uname -s)
    YC_ARCH=$(uname -m)

    if [ "${YC_OS}" != "Linux" ]; then
        yc_fail "Unsupported OS '${YC_OS}'. Supported platforms: Linux (x86_64, aarch64)."
    fi

    case "${YC_ARCH}" in
        x86_64|amd64)
            YC_TARGET_MUSL="x86_64-unknown-linux-musl"
            YC_TARGET_GNU="x86_64-unknown-linux-gnu"
            YC_TARGET="${YC_TARGET_MUSL}"
            ;;
        aarch64|arm64)
            YC_TARGET_MUSL="aarch64-unknown-linux-musl"
            YC_TARGET_GNU="aarch64-unknown-linux-gnu"
            YC_TARGET="${YC_TARGET_MUSL}"
            ;;
        *)
            yc_fail "Unsupported CPU architecture '${YC_ARCH}'. Supported: Linux x86_64, aarch64."
            ;;
    esac
}

yc_select_downloader() {
    if command -v curl >/dev/null 2>&1; then
        YC_DL="curl"
    elif command -v wget >/dev/null 2>&1; then
        YC_DL="wget"
    else
        yc_fail "Neither curl nor wget was found. Install curl or wget and retry."
    fi
}

yc_require_https_url() {
    case "$1" in
        https://*)
            return 0
            ;;
        http://*)
            yc_fail "Refusing non-HTTPS URL: $1"
            ;;
        *)
            yc_fail "Refusing unsupported URL scheme: $1"
            ;;
    esac
}

yc_validate_version_tag() {
    case "$1" in
        v[0-9]*.[0-9]*.[0-9]*)
            if printf '%s\n' "$1" | grep -qE '^v[0-9]+\.[0-9]+\.[0-9]+$'; then
                return 0
            fi
            ;;
    esac
    yc_fail "Invalid release tag '$1'. Expected semantic version like v1.0.0."
}

yc_validate_safe_path_for_shell() {
    case "$1" in
        *'"'*|*"'"*|*'$'*|*'`'*|*\\*|*'*'*|*'?'*|*'['*|*']'*|*':'*)
            yc_fail "Refusing to write unsafe path '$1' into shell startup file."
            ;;
    esac
    YC_NL_CHECK=$(printf '%s' "$1" | wc -l | awk '{print $1}')
    if [ "${YC_NL_CHECK}" -ne 0 ]; then
        yc_fail "Refusing to write multiline path into shell startup file."
    fi
}

yc_resolve_latest_tag() {
    YC_LATEST_URL="${YC_REPO_URL}/releases/latest"
    yc_require_https_url "${YC_LATEST_URL}"

    if [ "${YC_DL}" = "curl" ]; then
        YC_FINAL_URL=$(curl --proto '=https' --tlsv1.2 -fsSL -o /dev/null -w '%{url_effective}' "${YC_LATEST_URL}") || yc_fail "Could not reach ${YC_LATEST_URL}."
    else
        YC_WGET_HDR=$(wget --https-only --secure-protocol=TLSv1_2 --server-response --max-redirect=5 -qO /dev/null "${YC_LATEST_URL}" 2>&1 || true)
        YC_FINAL_URL=$(printf '%s\n' "${YC_WGET_HDR}" | awk 'tolower($1)=="location:" {url=$2} END {gsub(/\r/,"",url); print url}')
        if [ -z "${YC_FINAL_URL}" ]; then
            YC_FINAL_URL=$(printf '%s\n' "${YC_WGET_HDR}" | awk '/^Location:/ {url=$2} END {gsub(/\r/,"",url); print url}')
        fi
    fi

    YC_TAG="${YC_FINAL_URL##*/}"
    if [ -z "${YC_TAG}" ] || [ "${YC_TAG}" = "latest" ]; then
        yc_fail "Could not determine the latest release tag from ${YC_LATEST_URL}."
    fi
}

yc_http_get_stdout() {
    yc_require_https_url "$1"
    if [ "${YC_DL}" = "curl" ]; then
        curl --proto '=https' --tlsv1.2 -fsSL "$1"
    else
        wget --https-only --secure-protocol=TLSv1_2 -qO- "$1"
    fi
}

yc_http_download_file() {
    yc_require_https_url "$1"
    if [ "${YC_DL}" = "curl" ]; then
        curl --proto '=https' --tlsv1.2 -fsSL -o "$2" "$1"
    else
        wget --https-only --secure-protocol=TLSv1_2 -qO "$2" "$1"
    fi
}

yc_sha256_file() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        yc_fail "Neither sha256sum nor shasum is available to verify download integrity."
    fi
}

yc_extract_checksum() {
    YC_SUMS_TEXT="$1"
    YC_ARCHIVE_NAME="$2"
    printf '%s\n' "${YC_SUMS_TEXT}" | awk -v target="${YC_ARCHIVE_NAME}" '
        {
            file = $2
            sub(/^\*/, "", file)
            sub(/^\.\//, "", file)
            if (file == target) {
                print $1
                exit 0
            }
        }
    '
}

yc_normalize_version() {
    YC_V="$1"
    case "${YC_V}" in
        v*) printf '%s' "${YC_V}" ;;
        *)  printf 'v%s' "${YC_V}" ;;
    esac
}

yc_compare_versions() {
    # Echoes -1 if $1 < $2, 0 if equal, 1 if $1 > $2 (strip leading v)
    YC_V1="${1#v}"
    YC_V2="${2#v}"
    awk -v a="${YC_V1}" -v b="${YC_V2}" '
        BEGIN {
            n1 = split(a, p1, ".")
            n2 = split(b, p2, ".")
            max = (n1 > n2) ? n1 : n2
            for (i = 1; i <= max; i++) {
                v1 = (i <= n1) ? p1[i] + 0 : 0
                v2 = (i <= n2) ? p2[i] + 0 : 0
                if (v1 < v2) { print -1; exit 0 }
                if (v1 > v2) { print 1; exit 0 }
            }
            print 0
        }
    '
}

yc_read_installed_version() {
    YC_INSTALLED_VERSION=""
    if [ -f "${YC_MANIFEST_FILE}" ]; then
        YC_INSTALLED_VERSION=$(awk -F '\t' '$1 == "VERSION" { print $2; exit 0 }' "${YC_MANIFEST_FILE}")
    elif [ -x "${YC_BIN_DIR}/yalda-calendar" ]; then
        YC_VER_OUT=$("${YC_BIN_DIR}/yalda-calendar" --version 2>/dev/null || true)
        YC_VER_NUM=$(printf '%s' "${YC_VER_OUT}" | awk '{for(i=1;i<=NF;i++) if($i ~ /^v?[0-9]+\.[0-9]+\.[0-9]+$/) {print $i; exit 0}}')
        if [ -n "${YC_VER_NUM}" ]; then
            YC_INSTALLED_VERSION=$(yc_normalize_version "${YC_VER_NUM}")
        fi
    fi
}

yc_check_ycal_conflict() {
    YC_INSTALL_YCAL=1
    YC_YCAL_CONFLICT_PATH=""

    YC_TARGET_YCAL="${YC_BIN_DIR}/ycal"
    if [ -e "${YC_TARGET_YCAL}" ] || [ -L "${YC_TARGET_YCAL}" ]; then
        YC_IS_OURS=0
        if [ -f "${YC_MANIFEST_FILE}" ]; then
            if awk -F '\t' -v p="${YC_TARGET_YCAL}" '$1 == "CREATED_FILE" && $2 == p { found=1 } END { exit !found }' "${YC_MANIFEST_FILE}"; then
                YC_IS_OURS=1
            fi
        fi
        if [ "${YC_IS_OURS}" -eq 0 ] && [ -f "${YC_BIN_DIR}/yalda-calendar" ]; then
            if cmp -s "${YC_TARGET_YCAL}" "${YC_BIN_DIR}/yalda-calendar" 2>/dev/null; then
                YC_IS_OURS=1
            fi
        fi
        if [ "${YC_IS_OURS}" -eq 0 ]; then
            YC_INSTALL_YCAL=0
            YC_YCAL_CONFLICT_PATH="${YC_TARGET_YCAL}"
            return 0
        fi
    fi

    YC_PATH_YCAL=$(command -v ycal 2>/dev/null || true)
    if [ -n "${YC_PATH_YCAL}" ] && [ "${YC_PATH_YCAL}" != "${YC_TARGET_YCAL}" ]; then
        YC_INSTALL_YCAL=0
        YC_YCAL_CONFLICT_PATH="${YC_PATH_YCAL}"
    fi
}

yc_detect_login_shell() {
    if [ -n "${YC_SHELL_OVERRIDE}" ]; then
        YC_DETECTED_SHELL="${YC_SHELL_OVERRIDE##*/}"
        return 0
    fi

    YC_USER_NAME="${USER:-$(id -un 2>/dev/null || true)}"
    YC_PASSWD_SHELL=""
    if [ -n "${YC_USER_NAME}" ]; then
        if command -v getent >/dev/null 2>&1; then
            YC_PASSWD_SHELL=$(getent passwd "${YC_USER_NAME}" 2>/dev/null | awk -F: '{print $7}' || true)
        fi
        if [ -z "${YC_PASSWD_SHELL}" ] && [ -r /etc/passwd ]; then
            YC_PASSWD_SHELL=$(awk -F: -v u="${YC_USER_NAME}" '$1 == u {print $7; exit 0}' /etc/passwd)
        fi
    fi

    if [ -n "${YC_PASSWD_SHELL}" ]; then
        YC_DETECTED_SHELL="${YC_PASSWD_SHELL##*/}"
    elif [ -n "${SHELL:-}" ]; then
        YC_DETECTED_SHELL="${SHELL##*/}"
    else
        YC_DETECTED_SHELL="sh"
    fi
}

yc_resolve_shell_target() {
    case "${YC_DETECTED_SHELL}" in
        bash)
            if [ -f "${HOME}/.bashrc" ] || [ -L "${HOME}/.bashrc" ]; then
                YC_SHELL_FILE="${HOME}/.bashrc"
            else
                YC_SHELL_FILE="${HOME}/.bash_profile"
            fi
            YC_SHELL_KIND="posix"
            ;;
        zsh)
            YC_SHELL_FILE="${ZDOTDIR:-${HOME}}/.zshrc"
            YC_SHELL_KIND="posix"
            ;;
        fish)
            YC_SHELL_FILE="${YC_CONFIG_HOME}/fish/conf.d/yalda-calendar.fish"
            YC_SHELL_KIND="fish"
            ;;
        *)
            YC_SHELL_FILE="${HOME}/.profile"
            YC_SHELL_KIND="posix"
            ;;
    esac
}

yc_has_rw_tty() {
    (exec </dev/tty >/dev/tty) 2>/dev/null
}

yc_run_with_timeout() {
    YC_TO_SEC="$1"
    shift
    if command -v timeout >/dev/null 2>&1; then
        if command -v setsid >/dev/null 2>&1; then
            timeout "${YC_TO_SEC}" setsid "$@"
        else
            timeout "${YC_TO_SEC}" "$@"
        fi
        return $?
    fi
    if command -v setsid >/dev/null 2>&1; then
        setsid "$@" &
    else
        "$@" &
    fi
    YC_TO_PID=$!
    (
        sleep "${YC_TO_SEC}"
        kill -TERM "${YC_TO_PID}" 2>/dev/null || true
        sleep 1
        kill -KILL "${YC_TO_PID}" 2>/dev/null || true
    ) >/dev/null 2>&1 &
    YC_TO_WATCH=$!
    wait "${YC_TO_PID}" 2>/dev/null
    YC_TO_RC=$?
    kill "${YC_TO_WATCH}" 2>/dev/null || true
    wait "${YC_TO_WATCH}" 2>/dev/null || true
    return "${YC_TO_RC}"
}

yc_fresh_shell_resolves_bin() {
    YC_FRESH_SHELL="$1"
    YC_EXPECTED_BIN="${YC_BIN_DIR}/yalda-calendar"
    if [ ! -e "${YC_EXPECTED_BIN}" ]; then
        return 1
    fi
    YC_EXPECTED_REAL=$(yc_resolve_symlink_target "${YC_EXPECTED_BIN}")

    if ! command -v "${YC_FRESH_SHELL}" >/dev/null 2>&1; then
        return 2
    fi

    YC_FRESH_OUT=""
    YC_FRESH_RC=0
    case "${YC_FRESH_SHELL}" in
        bash)
            YC_FRESH_OUT=$(yc_run_with_timeout 10 bash -il -c 'command -v yalda-calendar' </dev/null 2>/dev/null) || YC_FRESH_RC=$?
            if [ "${YC_FRESH_RC}" -ne 0 ] || [ -z "${YC_FRESH_OUT}" ]; then
                YC_FRESH_RC=0
                YC_FRESH_OUT=$(yc_run_with_timeout 10 bash -i -c 'command -v yalda-calendar' </dev/null 2>/dev/null) || YC_FRESH_RC=$?
            fi
            ;;
        zsh)
            YC_FRESH_OUT=$(yc_run_with_timeout 10 zsh -il -c 'command -v yalda-calendar' </dev/null 2>/dev/null) || YC_FRESH_RC=$?
            ;;
        fish)
            YC_FRESH_OUT=$(yc_run_with_timeout 10 fish -il -c 'command -s yalda-calendar' </dev/null 2>/dev/null) || YC_FRESH_RC=$?
            ;;
        *)
            YC_FRESH_OUT=$(yc_run_with_timeout 10 "${YC_FRESH_SHELL}" -l -c 'command -v yalda-calendar' </dev/null 2>/dev/null) || YC_FRESH_RC=$?
            ;;
    esac

    if [ "${YC_FRESH_RC}" -eq 124 ] || [ "${YC_FRESH_RC}" -eq 137 ] || [ "${YC_FRESH_RC}" -eq 143 ]; then
        return 3
    fi
    if [ "${YC_FRESH_RC}" -ne 0 ] || [ -z "${YC_FRESH_OUT}" ]; then
        return 1
    fi

    YC_FOUND_PATH=$(printf '%s\n' "${YC_FRESH_OUT}" | awk 'NF {last=$0} END {print last}' | tr -d '\r')
    if [ -z "${YC_FOUND_PATH}" ] || [ ! -e "${YC_FOUND_PATH}" ]; then
        return 1
    fi
    YC_FOUND_REAL=$(yc_resolve_symlink_target "${YC_FOUND_PATH}")
    if [ "${YC_FOUND_REAL}" = "${YC_EXPECTED_REAL}" ]; then
        return 0
    fi
    return 1
}

yc_check_path_needed() {
    YC_NEED_PATH=1
    YC_FRESH_FOUND=0
    case ":${PATH:-}:" in
        *":${YC_BIN_DIR}:"*)
            YC_NEED_PATH=0
            ;;
    esac

    if [ "${YC_NEED_PATH}" -eq 1 ] && [ -x "${YC_BIN_DIR}/yalda-calendar" ]; then
        if yc_fresh_shell_resolves_bin "${YC_DETECTED_SHELL}"; then
            YC_NEED_PATH=0
            YC_FRESH_FOUND=1
        fi
    fi

    YC_PATH_BLOCK_PRESENT=0
    if [ "${YC_NEED_PATH}" -eq 1 ] && [ -f "${YC_SHELL_FILE}" ]; then
        if grep -Fq "# >>> yalda-calendar initialize >>>" "${YC_SHELL_FILE}"; then
            YC_PATH_BLOCK_PRESENT=1
        fi
    fi
}

yc_format_path_block() {
    if [ "${YC_SHELL_KIND}" = "fish" ]; then
        printf '# >>> yalda-calendar initialize >>>\n'
        # shellcheck disable=SC2016
        printf 'if not contains "%s" $PATH\n' "${YC_BIN_DIR}"
        # shellcheck disable=SC2016
        printf '    set -gx PATH $PATH "%s"\n' "${YC_BIN_DIR}"
        printf 'end\n'
        printf '# <<< yalda-calendar initialize <<<\n'
    else
        printf '# >>> yalda-calendar initialize >>>\n'
        # shellcheck disable=SC2016
        printf 'case ":$PATH:" in\n'
        printf '  *":%s:"*) ;;\n' "${YC_BIN_DIR}"
        # shellcheck disable=SC2016
        printf '  *) export PATH="$PATH:%s" ;;\n' "${YC_BIN_DIR}"
        printf 'esac\n'
        printf '# <<< yalda-calendar initialize <<<\n'
    fi
}

yc_print_plan() {
    printf '\n'
    if [ "${YC_SETUP_PATH_ONLY}" -eq 1 ]; then
        yc_info "PATH Setup Plan (--setup-path)"
        yc_note "Target bin:  ${YC_BIN_DIR}"
        yc_note "Shell:       ${YC_DETECTED_SHELL} (${YC_SHELL_FILE})"
    else
        yc_info "Installation Plan"
        if [ -n "${YC_INSTALLED_VERSION}" ]; then
            yc_note "Action:      Update (${YC_INSTALLED_VERSION} -> ${YC_VERSION})"
        else
            yc_note "Action:      Fresh install"
        fi
        yc_note "Version:     ${YC_VERSION}"
        yc_note "Platform:    ${YC_TARGET}"
        yc_note "Download:    ${YC_ARCHIVE_URL}"
        yc_note "SHA-256:     ${YC_EXPECTED_SHA}"
        yc_note "Destination: ${YC_BIN_DIR}"
        yc_note "Files to create:"
        yc_note "  - ${YC_BIN_DIR}/yalda-calendar"
        if [ "${YC_INSTALL_YCAL}" -eq 1 ]; then
            yc_note "  - ${YC_BIN_DIR}/ycal"
        else
            yc_note "  - (skipping ycal: existing command at ${YC_YCAL_CONFLICT_PATH})"
        fi
        yc_note "  - ${YC_MAN_DIR}/ycal.1"
        yc_note "  - ${YC_MAN_DIR}/yalda-calendar.1"
        yc_note "  - ${YC_MANIFEST_FILE}"
    fi

    if [ "${YC_NO_MODIFY_PATH}" -eq 1 ]; then
        yc_note "PATH setup:  Skipped (--no-modify-path)"
    elif [ "${YC_NEED_PATH}" -eq 0 ] && [ "${YC_FRESH_FOUND}" -eq 1 ]; then
        yc_note "PATH setup:  Not needed (fresh ${YC_DETECTED_SHELL} session already finds yalda-calendar)"
    elif [ "${YC_NEED_PATH}" -eq 0 ]; then
        yc_note "PATH setup:  Not needed (${YC_BIN_DIR} is already on current PATH)"
    elif [ "${YC_PATH_BLOCK_PRESENT}" -eq 1 ]; then
        yc_note "PATH setup:  Marker block already present in ${YC_SHELL_FILE}; will verify with fresh ${YC_DETECTED_SHELL} session"
    else
        yc_note "PATH checks: Will check current PATH, then run a fresh ${YC_DETECTED_SHELL} session (~10s timeout) before proposing edits"
        yc_note "PATH setup:  If not found, will back up ${YC_SHELL_FILE}, append marker block (with consent or --yes), check marker uniqueness and ${YC_DETECTED_SHELL} syntax, and re-verify in a fresh session"
        yc_note "Exact lines to add if needed:"
        yc_format_path_block | sed 's/^/      /'
    fi
    printf '\n'
}

yc_ask_tty_yn() {
    YC_PROMPT_MSG="$1"
    if ! yc_has_rw_tty; then
        return 2
    fi
    printf '%s [y/N] ' "${YC_PROMPT_MSG}" >/dev/tty
    IFS= read -r YC_REPLY </dev/tty || return 2
    case "${YC_REPLY}" in
        y|Y|yes|YES)
            return 0
            ;;
        *)
            return 1
            ;;
    esac
}

yc_resolve_symlink_target() {
    YC_CANDIDATE="$1"
    if [ -L "${YC_CANDIDATE}" ]; then
        if command -v readlink >/dev/null 2>&1; then
            readlink -f "${YC_CANDIDATE}"
        else
            printf '%s' "${YC_CANDIDATE}"
        fi
    else
        printf '%s' "${YC_CANDIDATE}"
    fi
}

yc_append_shell_block() {
    YC_TARGET="$1"
    yc_validate_safe_path_for_shell "${YC_BIN_DIR}"
    YC_REAL_TARGET=$(yc_resolve_symlink_target "${YC_TARGET}")
    YC_IS_SYMLINK=0
    if [ -L "${YC_TARGET}" ]; then
        YC_IS_SYMLINK=1
        yc_warn "Notice: ${YC_TARGET} is a symlink; editing target ${YC_REAL_TARGET} in place."
    fi

    YC_PARENT_DIR=$(dirname "${YC_REAL_TARGET}")
    if [ ! -d "${YC_PARENT_DIR}" ]; then
        mkdir -p "${YC_PARENT_DIR}" || yc_fail "Could not create directory ${YC_PARENT_DIR}."
        yc_record_rollback "RM_DIR" "${YC_PARENT_DIR}" ""
    fi

    YC_BACKUP_USED=""
    YC_EDITED_SHELL_CREATED=0
    if [ -f "${YC_REAL_TARGET}" ]; then
        YC_STAMP=$(date +%Y%m%d%H%M%S)
        YC_BACKUP_PATH="${YC_REAL_TARGET}.bak.${YC_STAMP}"
        if [ -e "${YC_BACKUP_PATH}" ]; then
            YC_BACKUP_PATH="${YC_REAL_TARGET}.bak.${YC_STAMP}.$$"
        fi
        YC_BAK_IDX=1
        while [ -e "${YC_BACKUP_PATH}" ]; do
            YC_BACKUP_PATH="${YC_REAL_TARGET}.bak.${YC_STAMP}.$$.${YC_BAK_IDX}"
            YC_BAK_IDX=$((YC_BAK_IDX + 1))
        done
        cp -p "${YC_REAL_TARGET}" "${YC_BACKUP_PATH}" || yc_fail "Could not back up ${YC_REAL_TARGET}."
        yc_record_rollback "RESTORE_FILE" "${YC_REAL_TARGET}" "${YC_BACKUP_PATH}"
        YC_BACKUP_USED="${YC_BACKUP_PATH}"

        YC_USE_CRLF=0
        if grep -q "$(printf '\r')" "${YC_REAL_TARGET}" 2>/dev/null; then
            YC_USE_CRLF=1
        fi

        # Ensure trailing newline before appending
        YC_LAST_CHAR=$(tail -c 1 "${YC_REAL_TARGET}" 2>/dev/null | wc -c | awk '{print $1}')
        if [ -s "${YC_REAL_TARGET}" ] && [ "${YC_LAST_CHAR}" -ne 0 ]; then
            YC_LAST_NL=$(tail -c 1 "${YC_REAL_TARGET}" 2>/dev/null | grep -c '^$' || true)
            if [ "${YC_LAST_NL}" -eq 0 ]; then
                if [ "${YC_USE_CRLF}" -eq 1 ]; then
                    printf '\r\n' >> "${YC_REAL_TARGET}" || yc_fail "Failed writing to ${YC_REAL_TARGET}."
                else
                    printf '\n' >> "${YC_REAL_TARGET}" || yc_fail "Failed writing to ${YC_REAL_TARGET}."
                fi
            fi
        fi

        if [ "${YC_USE_CRLF}" -eq 1 ]; then
            yc_format_path_block | awk '{printf "%s\r\n", $0}' >> "${YC_REAL_TARGET}" || yc_fail "Failed appending PATH block to ${YC_REAL_TARGET}."
        else
            yc_format_path_block >> "${YC_REAL_TARGET}" || yc_fail "Failed appending PATH block to ${YC_REAL_TARGET}."
        fi
    else
        yc_format_path_block > "${YC_REAL_TARGET}" || yc_fail "Failed creating ${YC_REAL_TARGET}."
        yc_record_rollback "RM_FILE" "${YC_REAL_TARGET}" ""
        YC_EDITED_SHELL_CREATED=1
    fi

    YC_EDITED_SHELL_TARGET="${YC_TARGET}"
    YC_EDITED_SHELL_BACKUP="${YC_BACKUP_USED}"
    if [ "${YC_IS_SYMLINK}" -eq 1 ]; then
        yc_ok "Updated ${YC_TARGET} (target: ${YC_REAL_TARGET})"
    else
        yc_ok "Updated ${YC_TARGET}"
    fi
    if [ -n "${YC_BACKUP_USED}" ]; then
        yc_note "Backup saved at: ${YC_BACKUP_USED}"
    fi
}

yc_verify_marker_uniqueness() {
    YC_CHECK_FILE=$(yc_resolve_symlink_target "$1")
    YC_START_COUNT=$(grep -Fc "# >>> yalda-calendar initialize >>>" "${YC_CHECK_FILE}" 2>/dev/null || true)
    YC_END_COUNT=$(grep -Fc "# <<< yalda-calendar initialize <<<" "${YC_CHECK_FILE}" 2>/dev/null || true)
    [ "${YC_START_COUNT}" -eq 1 ] && [ "${YC_END_COUNT}" -eq 1 ]
}

yc_check_shell_syntax() {
    YC_SYN_SHELL="$1"
    YC_SYN_FILE=$(yc_resolve_symlink_target "$2")
    if ! command -v "${YC_SYN_SHELL}" >/dev/null 2>&1; then
        return 2
    fi
    case "${YC_SYN_SHELL}" in
        bash)
            bash -n "${YC_SYN_FILE}" >/dev/null 2>&1 || return 1
            ;;
        zsh)
            zsh -n "${YC_SYN_FILE}" >/dev/null 2>&1 || return 1
            ;;
        fish)
            fish --no-execute "${YC_SYN_FILE}" >/dev/null 2>&1 || return 1
            ;;
        *)
            "${YC_SYN_SHELL}" -n "${YC_SYN_FILE}" >/dev/null 2>&1 || return 1
            ;;
    esac
    return 0
}

yc_rollback_shell_edit() {
    YC_RB_TARGET=$(yc_resolve_symlink_target "${YC_EDITED_SHELL_TARGET}")
    if [ "${YC_EDITED_SHELL_CREATED}" -eq 1 ]; then
        rm -f "${YC_RB_TARGET}" 2>/dev/null || true
        YC_PATH_REASON="syntax or marker check failed; removed newly created ${YC_EDITED_SHELL_TARGET}"
    elif [ -n "${YC_EDITED_SHELL_BACKUP}" ] && [ -f "${YC_EDITED_SHELL_BACKUP}" ]; then
        mv "${YC_EDITED_SHELL_BACKUP}" "${YC_RB_TARGET}" 2>/dev/null || cp -p "${YC_EDITED_SHELL_BACKUP}" "${YC_RB_TARGET}" 2>/dev/null || true
        YC_PATH_REASON="syntax or marker check failed; restored backup ${YC_EDITED_SHELL_BACKUP} to ${YC_EDITED_SHELL_TARGET}"
    else
        YC_PATH_REASON="syntax or marker check failed; could not locate backup for ${YC_EDITED_SHELL_TARGET}"
    fi
    YC_DID_EDIT_SHELL=0
    YC_EDITED_SHELL_TARGET=""
    YC_EDITED_SHELL_BACKUP=""
    YC_EDITED_SHELL_CREATED=0
    YC_PATH_OUTCOME="failed and rolled back"
    yc_err "Shell file verification failed; rolled back changes (${YC_PATH_REASON})."
}

yc_run_path_step() {
    YC_DID_EDIT_SHELL=0
    YC_EDITED_SHELL_TARGET=""
    YC_EDITED_SHELL_BACKUP=""
    YC_EDITED_SHELL_CREATED=0
    YC_PATH_OUTCOME=""
    YC_PATH_REASON=""
    YC_SKIP_CONSENT_REASON=""

    if [ "${YC_NO_MODIFY_PATH}" -eq 1 ]; then
        YC_PATH_OUTCOME="skipped"
        YC_PATH_REASON="--no-modify-path was given"
        return 0
    fi

    case ":${PATH:-}:" in
        *":${YC_BIN_DIR}:"*)
            YC_NEED_PATH=0
            YC_PATH_OUTCOME="already on path"
            return 0
            ;;
    esac

    YC_NEED_PATH=1
    YC_FRESH_RC=0
    yc_fresh_shell_resolves_bin "${YC_DETECTED_SHELL}" || YC_FRESH_RC=$?
    if [ "${YC_FRESH_RC}" -eq 0 ]; then
        YC_NEED_PATH=0
        YC_FRESH_FOUND=1
        YC_PATH_OUTCOME="fresh session found"
        yc_ok "A fresh ${YC_DETECTED_SHELL} session already finds yalda-calendar; no shell file edit is needed."
        yc_note "Opening a new terminal or logging in again will pick it up automatically."
        return 0
    fi

    if [ -f "${YC_SHELL_FILE}" ] && grep -Fq "# >>> yalda-calendar initialize >>>" "${YC_SHELL_FILE}"; then
        YC_PATH_BLOCK_PRESENT=1
        YC_PATH_OUTCOME="already configured"
        return 0
    fi
    YC_PATH_BLOCK_PRESENT=0

    YC_SHOULD_EDIT=0
    if yc_has_rw_tty; then
        YC_TTY_AVAILABLE=1
    else
        YC_TTY_AVAILABLE=0
    fi

    if [ "${YC_YES}" -eq 1 ]; then
        if [ "${YC_TTY_AVAILABLE}" -eq 1 ]; then
            YC_SKIP_CONSENT_REASON="Skipping confirmation because --yes was given."
        else
            YC_SKIP_CONSENT_REASON="Skipping confirmation because --yes was given and no terminal is available."
        fi
        yc_note "${YC_SKIP_CONSENT_REASON}"
        YC_SHOULD_EDIT=1
    elif [ "${YC_TTY_AVAILABLE}" -eq 1 ]; then
        yc_ask_tty_yn "Add ${YC_BIN_DIR} to PATH in ${YC_SHELL_FILE}?"
        YC_ANS=$?
        if [ "${YC_ANS}" -eq 0 ]; then
            YC_SHOULD_EDIT=1
        elif [ "${YC_ANS}" -eq 2 ]; then
            YC_SKIP_CONSENT_REASON="Skipping shell file edit because no terminal is available to ask you, and --yes was not given."
            yc_warn "${YC_SKIP_CONSENT_REASON}"
            YC_PATH_OUTCOME="manual needed"
        else
            yc_note "Declined shell file edit; continuing without modifying shell files."
            YC_PATH_OUTCOME="declined"
        fi
    else
        YC_SKIP_CONSENT_REASON="Skipping shell file edit because no terminal is available to ask you, and --yes was not given."
        yc_warn "${YC_SKIP_CONSENT_REASON}"
        YC_PATH_OUTCOME="manual needed"
    fi

    if [ "${YC_SHOULD_EDIT}" -eq 0 ]; then
        return 0
    fi

    yc_append_shell_block "${YC_SHELL_FILE}"
    YC_DID_EDIT_SHELL=1

    if ! yc_verify_marker_uniqueness "${YC_SHELL_FILE}"; then
        yc_rollback_shell_edit
        return 0
    fi

    YC_SYN_RC=0
    yc_check_shell_syntax "${YC_DETECTED_SHELL}" "${YC_SHELL_FILE}" || YC_SYN_RC=$?
    if [ "${YC_SYN_RC}" -eq 1 ]; then
        yc_rollback_shell_edit
        return 0
    fi

    YC_POST_RC=0
    yc_fresh_shell_resolves_bin "${YC_DETECTED_SHELL}" || YC_POST_RC=$?
    if [ "${YC_POST_RC}" -eq 0 ]; then
        YC_PATH_OUTCOME="verified"
        yc_ok "PATH verification: verified (a fresh ${YC_DETECTED_SHELL} session finds yalda-calendar)."
    elif [ "${YC_POST_RC}" -eq 2 ]; then
        YC_PATH_OUTCOME="edited but not verified"
        YC_PATH_REASON="target shell '${YC_DETECTED_SHELL}' is not installed"
        yc_warn "PATH verification: edited but not verified (${YC_PATH_REASON})."
    elif [ "${YC_POST_RC}" -eq 3 ]; then
        YC_PATH_OUTCOME="edited but not verified"
        YC_PATH_REASON="fresh ${YC_DETECTED_SHELL} session check timed out after 10s"
        yc_warn "PATH verification: edited but not verified (${YC_PATH_REASON})."
    else
        YC_PATH_OUTCOME="edited but not verified"
        YC_PATH_REASON="a fresh ${YC_DETECTED_SHELL} session still did not resolve yalda-calendar"
        yc_warn "PATH verification: edited but not verified (${YC_PATH_REASON})."
    fi
}

yc_atomic_install_file() {
    YC_SRC="$1"
    YC_DST="$2"
    YC_MODE="$3"
    YC_TMP_DST=$(mktemp "${YC_DST}.tmp.XXXXXX") || yc_fail "Could not create staging file for ${YC_DST}."

    if [ -f "${YC_DST}" ]; then
        YC_BIN_BAK="${YC_TMP_DIR}/$(basename "${YC_DST}").prev"
        cp -p "${YC_DST}" "${YC_BIN_BAK}" || yc_fail "Could not stage backup of ${YC_DST}."
        yc_record_rollback "RESTORE_FILE" "${YC_DST}" "${YC_BIN_BAK}"
    else
        yc_record_rollback "RM_FILE" "${YC_DST}" ""
    fi

    cp "${YC_SRC}" "${YC_TMP_DST}" || yc_fail "Could not stage ${YC_DST}."
    chmod "${YC_MODE}" "${YC_TMP_DST}" || { rm -f "${YC_TMP_DST}"; yc_fail "Could not set permissions on ${YC_DST}."; }
    mv "${YC_TMP_DST}" "${YC_DST}" || { rm -f "${YC_TMP_DST}"; yc_fail "Could not move ${YC_DST} into place."; }
}

yc_atomic_install_binary() {
    yc_atomic_install_file "$1" "$2" 0755
}

yc_write_manifest() {
    mkdir -p "${YC_MANIFEST_DIR}" || yc_fail "Could not create manifest directory ${YC_MANIFEST_DIR}."
    YC_NOW_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    YC_TMP_MANIFEST=$(mktemp "${YC_MANIFEST_DIR}/install-manifest.tsv.XXXXXX") || yc_fail "Could not create temporary manifest."

    {
        if [ "${YC_SETUP_PATH_ONLY}" -eq 1 ] && [ -f "${YC_MANIFEST_FILE}" ]; then
            awk -F '\t' '$1 == "VERSION" || $1 == "INSTALLED_AT" || $1 == "BIN_DIR" || $1 == "CREATED_FILE" {print $0}' "${YC_MANIFEST_FILE}"
        else
            printf 'VERSION\t%s\n' "${YC_VERSION}"
            printf 'INSTALLED_AT\t%s\n' "${YC_NOW_UTC}"
            printf 'BIN_DIR\t%s\n' "${YC_BIN_DIR}"
            printf 'CREATED_FILE\t%s\n' "${YC_BIN_DIR}/yalda-calendar"
            if [ "${YC_INSTALL_YCAL}" -eq 1 ]; then
                printf 'CREATED_FILE\t%s\n' "${YC_BIN_DIR}/ycal"
            fi
            if [ "${YC_INSTALL_MAN}" -eq 1 ]; then
                printf 'CREATED_FILE\t%s\n' "${YC_MAN_DIR}/ycal.1"
                printf 'CREATED_FILE\t%s\n' "${YC_MAN_DIR}/yalda-calendar.1"
            fi
        fi
        if [ "${YC_DID_EDIT_SHELL}" -eq 1 ] && [ "${YC_EDITED_SHELL_CREATED}" -eq 1 ]; then
            printf 'CREATED_FILE\t%s\n' "${YC_EDITED_SHELL_TARGET}"
        fi
        # Preserve previous EDITED_SHELL records if still present
        if [ -f "${YC_MANIFEST_FILE}" ]; then
            awk -F '\t' '$1 == "EDITED_SHELL" {print $0}' "${YC_MANIFEST_FILE}"
        fi
        if [ "${YC_DID_EDIT_SHELL}" -eq 1 ] && [ "${YC_EDITED_SHELL_CREATED}" -eq 0 ]; then
            printf 'EDITED_SHELL\t%s\t%s\n' "${YC_EDITED_SHELL_TARGET}" "${YC_EDITED_SHELL_BACKUP}"
        fi
    } > "${YC_TMP_MANIFEST}" || yc_fail "Could not write temporary manifest."

    if [ -d "${YC_MANIFEST_FILE}" ]; then
        yc_fail "Manifest path ${YC_MANIFEST_FILE} is a directory; cannot save install manifest."
    fi
    mv "${YC_TMP_MANIFEST}" "${YC_MANIFEST_FILE}" || { rm -f "${YC_TMP_MANIFEST}"; yc_fail "Could not save install manifest at ${YC_MANIFEST_FILE}."; }
}

yc_print_manual_path_steps() {
    yc_note "To configure PATH manually, run this safe append command:"
    if [ "${YC_SHELL_KIND}" = "fish" ]; then
        printf "mkdir -p \"%s\" && printf '%%s\\n' '# >>> yalda-calendar initialize >>>' 'if not contains \"%s\" \$PATH' '    set -gx PATH \$PATH \"%s\"' 'end' '# <<< yalda-calendar initialize <<<' >> \"%s\"\n" \
            "$(dirname "${YC_SHELL_FILE}")" "${YC_BIN_DIR}" "${YC_BIN_DIR}" "${YC_SHELL_FILE}"
    else
        printf "printf '%%s\\n' '# >>> yalda-calendar initialize >>>' 'case \":\$PATH:\" in' '  *\":%s:\"*) ;;' '  *) export PATH=\"\$PATH:%s\" ;;' 'esac' '# <<< yalda-calendar initialize <<<' >> \"%s\"\n" \
            "${YC_BIN_DIR}" "${YC_BIN_DIR}" "${YC_SHELL_FILE}"
    fi
    yc_note "Or copy and paste these exact lines into ${YC_SHELL_FILE} by hand:"
    yc_format_path_block
    yc_note "Or finish PATH setup later with:"
    yc_note "  curl -fsSL ${YC_REPO_URL}/releases/latest/download/install.sh | sh -s -- --setup-path"
    yc_note "  (or if downloaded locally: sh install.sh --setup-path)"
}

yc_print_summary() {
    printf '\n'
    if [ "${YC_SETUP_PATH_ONLY}" -eq 1 ]; then
        yc_ok "Yalda Calendar PATH setup finished."
    else
        yc_ok "Yalda Calendar ${YC_VERSION} is installed!"
        if [ -n "${YC_INSTALLED_VERSION}" ]; then
            yc_note "Updated from ${YC_INSTALLED_VERSION} to ${YC_VERSION}."
        fi
        yc_note "Installed binaries:"
        yc_note "  - ${YC_BIN_DIR}/yalda-calendar"
        if [ "${YC_INSTALL_YCAL}" -eq 1 ]; then
            yc_note "  - ${YC_BIN_DIR}/ycal"
        else
            yc_warn "Skipped installing 'ycal' because ${YC_YCAL_CONFLICT_PATH} already exists."
            yc_note "To use a shortcut in your shell, add: alias ycal='yalda-calendar'"
        fi
        if [ "${YC_INSTALL_MAN}" -eq 1 ]; then
            yc_note "Installed manual pages:"
            yc_note "  - ${YC_MAN_DIR}/ycal.1"
            yc_note "  - ${YC_MAN_DIR}/yalda-calendar.1"
        fi
    fi
    yc_note "Install record: ${YC_MANIFEST_FILE}"

    case "${YC_PATH_OUTCOME}" in
        verified)
            yc_ok "PATH outcome: verified (a fresh ${YC_DETECTED_SHELL} session finds yalda-calendar)."
            yc_note "Shell file changed: ${YC_EDITED_SHELL_TARGET}"
            if [ -n "${YC_EDITED_SHELL_BACKUP}" ]; then
                yc_note "Backup location:    ${YC_EDITED_SHELL_BACKUP}"
            fi
            yc_note "Note: only ${YC_DETECTED_SHELL} was configured; use --shell <name> for others."
            yc_note "To load the updated file in this terminal, run:"
            if [ "${YC_SHELL_KIND}" = "fish" ]; then
                yc_note "  source \"${YC_SHELL_FILE}\""
            else
                yc_note "  . \"${YC_SHELL_FILE}\""
            fi
            ;;
        "edited but not verified")
            yc_warn "PATH outcome: edited but not verified (${YC_PATH_REASON})."
            yc_note "Shell file changed: ${YC_EDITED_SHELL_TARGET}"
            if [ -n "${YC_EDITED_SHELL_BACKUP}" ]; then
                yc_note "Backup location:    ${YC_EDITED_SHELL_BACKUP}"
            fi
            ;;
        "failed and rolled back")
            yc_err "PATH outcome: failed and rolled back (${YC_PATH_REASON})."
            yc_print_manual_path_steps
            ;;
        "fresh session found")
            yc_ok "PATH outcome: no shell file edit needed (a fresh ${YC_DETECTED_SHELL} session already finds yalda-calendar)."
            yc_note "Opening a new terminal or logging in again will pick it up."
            ;;
        "already on path")
            yc_ok "PATH outcome: ${YC_BIN_DIR} is already on your current PATH."
            ;;
        "already configured")
            yc_note "PATH outcome: marker block is already present in ${YC_SHELL_FILE}."
            ;;
        *)
            yc_warn "PATH was not modified (${YC_PATH_REASON:-no shell file edit was performed})."
            yc_print_manual_path_steps
            ;;
    esac

    yc_note "To use yalda-calendar in this current terminal right now, run:"
    yc_note "  export PATH=\"\$PATH:${YC_BIN_DIR}\""
    yc_note "A terminal that is already open does not pick up shell startup changes until you run source (or .) or open a new terminal."
    yc_note "Check version: ${YC_BIN_DIR}/yalda-calendar --version"
    yc_note "Uninstall:     curl -fsSL ${YC_REPO_URL}/releases/latest/download/install.sh | sh -s -- --uninstall"
    yc_note "Help:          ${YC_BIN_DIR}/yalda-calendar --help"
    printf '\n'
}

yc_cmd_status() {
    if [ ! -f "${YC_MANIFEST_FILE}" ]; then
        yc_info "Yalda Calendar is not recorded as installed (${YC_MANIFEST_FILE} not found)."
        if [ -x "${YC_BIN_DIR}/yalda-calendar" ]; then
            yc_note "Found binary at: ${YC_BIN_DIR}/yalda-calendar"
        fi
        return 0
    fi

    yc_info "Yalda Calendar Install Status"
    YC_ST_VER=$(awk -F '\t' '$1 == "VERSION" {print $2; exit 0}' "${YC_MANIFEST_FILE}")
    YC_ST_AT=$(awk -F '\t' '$1 == "INSTALLED_AT" {print $2; exit 0}' "${YC_MANIFEST_FILE}")
    YC_ST_BIN=$(awk -F '\t' '$1 == "BIN_DIR" {print $2; exit 0}' "${YC_MANIFEST_FILE}")
    yc_note "Version:      ${YC_ST_VER}"
    yc_note "Installed at: ${YC_ST_AT}"
    yc_note "Binary dir:   ${YC_ST_BIN}"
    yc_note "Manifest:     ${YC_MANIFEST_FILE}"
    yc_note "Created files:"
    awk -F '\t' '$1 == "CREATED_FILE" {print "  - " $2}' "${YC_MANIFEST_FILE}"
    YC_HAS_SHELL=$(awk -F '\t' '$1 == "EDITED_SHELL" {c++} END {print c+0}' "${YC_MANIFEST_FILE}")
    if [ "${YC_HAS_SHELL}" -gt 0 ]; then
        yc_note "Edited shell files:"
        awk -F '\t' '$1 == "EDITED_SHELL" {print "  - " $2 " (backup: " ($3 != "" ? $3 : "none") ")"}' "${YC_MANIFEST_FILE}"
    else
        yc_note "Edited shell files: none"
    fi
}

yc_strip_path_block() {
    YC_ST_TARGET="$1"
    YC_ST_REAL=$(yc_resolve_symlink_target "${YC_ST_TARGET}")
    if [ ! -f "${YC_ST_REAL}" ]; then
        return 0
    fi
    if ! grep -Fq "# >>> yalda-calendar initialize >>>" "${YC_ST_REAL}"; then
        return 0
    fi

    YC_ST_TMP="${YC_TMP_DIR}/clean_shell.$$"
    awk '
        /^# >>> yalda-calendar initialize >>>\r?$/ { skip=1; next }
        /^# <<< yalda-calendar initialize <<<\r?$/ { skip=0; next }
        !skip { print }
    ' "${YC_ST_REAL}" > "${YC_ST_TMP}" || yc_fail "Failed preparing cleaned content for ${YC_ST_REAL}."

    cat "${YC_ST_TMP}" > "${YC_ST_REAL}" || yc_fail "Failed restoring ${YC_ST_REAL}."
    rm -f "${YC_ST_TMP}"
    yc_ok "Removed Yalda Calendar PATH block from ${YC_ST_TARGET}"
}

yc_is_safe_manifest_path() {
    case "$1" in
        /*) ;;
        *) return 1 ;;
    esac
    case "$1" in
        *'*'*|*'?'*|*'['*|*']'*|*'..'*|*"'"*|*'"'*|*'$'*|*'`'*|*\\*)
            return 1
            ;;
    esac
    return 0
}

yc_validate_manifest_file_path() {
    yc_is_safe_manifest_path "$1" || return 1
    case "$1" in
        "${YC_BIN_DIR}/yalda-calendar"|"${YC_BIN_DIR}/ycal"|\
        "${YC_MAN_DIR}/ycal.1"|"${YC_MAN_DIR}/yalda-calendar.1"|\
        "${YC_CONFIG_HOME}/fish/conf.d/yalda-calendar.fish")
            return 0
            ;;
    esac
    if [ -n "${YC_MANIFEST_BIN_DIR:-}" ] && yc_is_safe_manifest_path "${YC_MANIFEST_BIN_DIR}"; then
        case "$1" in
            "${YC_MANIFEST_BIN_DIR}/yalda-calendar"|"${YC_MANIFEST_BIN_DIR}/ycal")
                return 0
                ;;
        esac
    fi
    return 1
}

yc_validate_manifest_shell_path() {
    yc_is_safe_manifest_path "$1" || return 1
    case "$1" in
        "${HOME}/.bashrc"|"${HOME}/.bash_profile"|\
        "${ZDOTDIR:-${HOME}}/.zshrc"|"${HOME}/.profile"|\
        "${YC_CONFIG_HOME}/fish/conf.d/yalda-calendar.fish")
            return 0
            ;;
    esac
    return 1
}

yc_cmd_uninstall() {
    YC_TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/yalda-uninstall.XXXXXX") || yc_fail "Could not create temporary directory."

    if [ -f "${YC_MANIFEST_FILE}" ]; then
        yc_info "Uninstalling Yalda Calendar using manifest ${YC_MANIFEST_FILE}..."
        YC_MANIFEST_BIN_DIR=$(awk -F '\t' '$1 == "BIN_DIR" {print $2; exit 0}' "${YC_MANIFEST_FILE}")
        YC_FILES=$(awk -F '\t' '$1 == "CREATED_FILE" {print $2}' "${YC_MANIFEST_FILE}")
        YC_OLD_IFS=$IFS
        IFS='
'
        set -f
        for YC_F in ${YC_FILES}; do
            if ! yc_validate_manifest_file_path "${YC_F}"; then
                yc_warn "Skipping unsafe manifest file entry: ${YC_F}"
                continue
            fi
            if [ -e "${YC_F}" ] || [ -L "${YC_F}" ]; then
                rm -f "${YC_F}" || yc_fail "Could not remove ${YC_F}."
                yc_ok "Removed ${YC_F}"
            fi
        done

        YC_SHELLS=$(awk -F '\t' '$1 == "EDITED_SHELL" {print $2}' "${YC_MANIFEST_FILE}")
        for YC_S in ${YC_SHELLS}; do
            if ! yc_validate_manifest_shell_path "${YC_S}"; then
                yc_warn "Skipping unsafe manifest shell entry: ${YC_S}"
                continue
            fi
            yc_strip_path_block "${YC_S}"
        done
        set +f
        IFS=$YC_OLD_IFS

        rm -f "${YC_MANIFEST_FILE}" || yc_fail "Could not remove manifest ${YC_MANIFEST_FILE}."
        rmdir "${YC_MANIFEST_DIR}" 2>/dev/null || true
        rmdir "${YC_MAN_DIR}" 2>/dev/null || true
        yc_ok "Removed install manifest."
    else
        yc_warn "Install manifest not found at ${YC_MANIFEST_FILE}."
        yc_note "Removing only files provably belonging to Yalda Calendar..."
        if [ -f "${YC_BIN_DIR}/yalda-calendar" ]; then
            if [ -f "${YC_BIN_DIR}/ycal" ] && cmp -s "${YC_BIN_DIR}/ycal" "${YC_BIN_DIR}/yalda-calendar" 2>/dev/null; then
                rm -f "${YC_BIN_DIR}/ycal"
                yc_ok "Removed ${YC_BIN_DIR}/ycal"
            fi
            rm -f "${YC_BIN_DIR}/yalda-calendar"
            yc_ok "Removed ${YC_BIN_DIR}/yalda-calendar"
        fi
        if [ -f "${YC_CONFIG_HOME}/fish/conf.d/yalda-calendar.fish" ]; then
            rm -f "${YC_CONFIG_HOME}/fish/conf.d/yalda-calendar.fish"
            yc_ok "Removed ${YC_CONFIG_HOME}/fish/conf.d/yalda-calendar.fish"
        fi
        for YC_CAND in "${HOME}/.bashrc" "${HOME}/.bash_profile" "${ZDOTDIR:-${HOME}}/.zshrc" "${HOME}/.profile"; do
            if [ -f "${YC_CAND}" ] && grep -Fq "# >>> yalda-calendar initialize >>>" "${YC_CAND}"; then
                yc_strip_path_block "${YC_CAND}"
            fi
        done
    fi

    if [ "${YC_PURGE}" -eq 1 ]; then
        YC_PURGE_CFG="${YC_CONFIG_HOME}/yalda-calendar"
        YC_PURGE_DATA="${YC_DATA_HOME}/yalda-calendar"
        YC_ANY_DATA=0
        yc_info "Paths queued for --purge:"
        if [ -e "${YC_PURGE_CFG}" ]; then
            yc_note "  - ${YC_PURGE_CFG}"
            YC_ANY_DATA=1
        fi
        if [ -e "${YC_PURGE_DATA}" ]; then
            yc_note "  - ${YC_PURGE_DATA}"
            YC_ANY_DATA=1
        fi
        if [ "${YC_ANY_DATA}" -eq 0 ]; then
            yc_note "No user settings or data directories found."
        else
            # --yes intentionally does NOT bypass --purge confirmation
            if yc_ask_tty_yn "Permanently delete these user settings and data directories?"; then
                [ -e "${YC_PURGE_CFG}" ] && rm -rf "${YC_PURGE_CFG}" && yc_ok "Purged ${YC_PURGE_CFG}"
                [ -e "${YC_PURGE_DATA}" ] && rm -rf "${YC_PURGE_DATA}" && yc_ok "Purged ${YC_PURGE_DATA}"
            else
                yc_note "Purge cancelled; user settings and data were kept."
            fi
        fi
    else
        yc_note "User settings and data (if any) were preserved."
    fi

    yc_cleanup_tmp
}

yc_cmd_install() {
    yc_detect_platform
    yc_select_downloader
    yc_read_installed_version

    if [ -n "${YC_REQ_VERSION}" ]; then
        YC_VERSION=$(yc_normalize_version "${YC_REQ_VERSION}")
        yc_validate_version_tag "${YC_VERSION}"
    else
        yc_info "Checking latest Yalda Calendar release..."
        yc_resolve_latest_tag
        YC_VERSION=$(yc_normalize_version "${YC_TAG}")
        yc_validate_version_tag "${YC_VERSION}"
    fi

    if [ -n "${YC_INSTALLED_VERSION}" ] && [ -z "${YC_REQ_VERSION}" ]; then
        YC_CMP=$(yc_compare_versions "${YC_VERSION}" "${YC_INSTALLED_VERSION}")
        if [ "${YC_CMP}" -lt 0 ]; then
            yc_fail "Refusing to downgrade from ${YC_INSTALLED_VERSION} to ${YC_VERSION}. Pass --version ${YC_VERSION} to force."
        fi
    fi

    YC_RELEASE_BASE="${YC_REPO_URL}/releases/download/${YC_VERSION}"
    YC_SUMS_URL="${YC_RELEASE_BASE}/SHA256SUMS"

    yc_info "Fetching release checksums for ${YC_VERSION}..."
    YC_SUMS_TEXT=$(yc_http_get_stdout "${YC_SUMS_URL}") || yc_fail "Could not download SHA256SUMS from ${YC_SUMS_URL}."

    YC_TARGET="${YC_TARGET_MUSL}"
    YC_ARCHIVE_NAME="yalda-calendar-${YC_VERSION}-${YC_TARGET}.tar.gz"
    YC_EXPECTED_SHA=$(yc_extract_checksum "${YC_SUMS_TEXT}" "${YC_ARCHIVE_NAME}")
    if [ -z "${YC_EXPECTED_SHA}" ]; then
        YC_TARGET="${YC_TARGET_GNU}"
        YC_ARCHIVE_NAME="yalda-calendar-${YC_VERSION}-${YC_TARGET}.tar.gz"
        YC_EXPECTED_SHA=$(yc_extract_checksum "${YC_SUMS_TEXT}" "${YC_ARCHIVE_NAME}")
    fi
    YC_ARCHIVE_URL="${YC_RELEASE_BASE}/${YC_ARCHIVE_NAME}"
    if [ -z "${YC_EXPECTED_SHA}" ]; then
        yc_fail "No checksum found for ${YC_TARGET_MUSL} or ${YC_TARGET_GNU} in SHA256SUMS."
    fi

    yc_check_ycal_conflict
    yc_detect_login_shell
    yc_resolve_shell_target
    yc_check_path_needed
    yc_print_plan

    if [ "${YC_DRY_RUN}" -eq 1 ]; then
        yc_ok "Dry run complete. No files were downloaded or modified."
        return 0
    fi

    YC_TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/yalda-install.XXXXXX") || yc_fail "Could not create temporary directory."
    YC_ROLLBACK_FILE="${YC_TMP_DIR}/rollback.tsv"
    : > "${YC_ROLLBACK_FILE}"
    YC_ROLLBACK_ARMED=1
    trap 'yc_fail "Interrupted during installation."' INT TERM

    YC_ARCHIVE_PATH="${YC_TMP_DIR}/${YC_ARCHIVE_NAME}"
    yc_info "Downloading ${YC_ARCHIVE_NAME}..."
    yc_http_download_file "${YC_ARCHIVE_URL}" "${YC_ARCHIVE_PATH}" || yc_fail "Failed to download ${YC_ARCHIVE_URL}."

    yc_info "Verifying SHA-256 checksum..."
    YC_ACTUAL_SHA=$(yc_sha256_file "${YC_ARCHIVE_PATH}")
    if [ "${YC_ACTUAL_SHA}" != "${YC_EXPECTED_SHA}" ]; then
        yc_fail "Checksum mismatch for ${YC_ARCHIVE_NAME}: expected ${YC_EXPECTED_SHA}, got ${YC_ACTUAL_SHA}."
    fi
    yc_ok "Checksum verified."

    YC_EXTRACT_DIR="${YC_TMP_DIR}/extract"
    mkdir -p "${YC_EXTRACT_DIR}" || yc_fail "Could not create extraction directory."
    tar -xzf "${YC_ARCHIVE_PATH}" -C "${YC_EXTRACT_DIR}" || yc_fail "Failed to extract ${YC_ARCHIVE_NAME}."

    [ -f "${YC_EXTRACT_DIR}/yalda-calendar" ] || yc_fail "Archive is missing the yalda-calendar binary."

    if [ ! -d "${YC_BIN_DIR}" ]; then
        mkdir -p "${YC_BIN_DIR}" || yc_fail "Could not create destination directory ${YC_BIN_DIR}."
        yc_record_rollback "RM_DIR" "${YC_BIN_DIR}" ""
    fi

    yc_info "Installing binaries into ${YC_BIN_DIR}..."
    yc_atomic_install_binary "${YC_EXTRACT_DIR}/yalda-calendar" "${YC_BIN_DIR}/yalda-calendar"
    if [ "${YC_INSTALL_YCAL}" -eq 1 ] && [ -f "${YC_EXTRACT_DIR}/ycal" ]; then
        yc_atomic_install_binary "${YC_EXTRACT_DIR}/ycal" "${YC_BIN_DIR}/ycal"
    else
        YC_INSTALL_YCAL=0
    fi

    YC_MAN_SRC_DIR=""
    if [ -f "${YC_EXTRACT_DIR}/man/ycal.1" ] && [ -f "${YC_EXTRACT_DIR}/man/yalda-calendar.1" ]; then
        YC_MAN_SRC_DIR="${YC_EXTRACT_DIR}/man"
    fi

    if [ -n "${YC_MAN_SRC_DIR}" ]; then
        if [ ! -d "${YC_MAN_DIR}" ]; then
            mkdir -p "${YC_MAN_DIR}" || yc_fail "Could not create man directory ${YC_MAN_DIR}."
            yc_record_rollback "RM_DIR" "${YC_MAN_DIR}" ""
        fi
        yc_info "Installing manual pages into ${YC_MAN_DIR}..."
        yc_atomic_install_file "${YC_MAN_SRC_DIR}/ycal.1" "${YC_MAN_DIR}/ycal.1" 0644
        yc_atomic_install_file "${YC_MAN_SRC_DIR}/yalda-calendar.1" "${YC_MAN_DIR}/yalda-calendar.1" 0644
        YC_INSTALL_MAN=1
    fi

    yc_run_path_step

    yc_write_manifest
    YC_ROLLBACK_ARMED=0
    trap - INT TERM
    yc_print_summary
    yc_cleanup_tmp
}

yc_cmd_setup_path() {
    if [ ! -f "${YC_MANIFEST_FILE}" ]; then
        yc_fail "No existing installation manifest found at ${YC_MANIFEST_FILE}. Install Yalda Calendar first."
    fi

    YC_MANIFEST_BIN_DIR=$(awk -F '\t' '$1 == "BIN_DIR" {print $2; exit 0}' "${YC_MANIFEST_FILE}")
    if [ -n "${YC_MANIFEST_BIN_DIR}" ]; then
        YC_BIN_DIR="${YC_MANIFEST_BIN_DIR}"
    fi

    if [ ! -x "${YC_BIN_DIR}/yalda-calendar" ]; then
        yc_fail "Installed binary not found at ${YC_BIN_DIR}/yalda-calendar. Reinstall Yalda Calendar first."
    fi

    yc_detect_login_shell
    yc_resolve_shell_target
    yc_check_path_needed
    yc_print_plan

    if [ "${YC_DRY_RUN}" -eq 1 ]; then
        yc_ok "Dry run complete. No files were modified."
        return 0
    fi

    YC_TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/yalda-setup-path.XXXXXX") || yc_fail "Could not create temporary directory."
    YC_ROLLBACK_FILE="${YC_TMP_DIR}/rollback.tsv"
    YC_ROLLBACK_ARMED=1
    trap 'yc_on_signal' INT TERM
    yc_run_path_step
    yc_write_manifest
    YC_ROLLBACK_ARMED=0
    trap - INT TERM
    yc_print_summary
    yc_cleanup_tmp
}

main() {
    yc_init_colors
    yc_parse_args "$@"
    yc_check_env

    case "${YC_MODE}" in
        status)
            yc_cmd_status
            ;;
        uninstall)
            yc_cmd_uninstall
            ;;
        setup-path)
            yc_cmd_setup_path
            ;;
        install)
            yc_cmd_install
            ;;
    esac
}

main "$@"
