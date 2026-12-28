#!/usr/bin/env bash
# HiTechCloud hitechcloud-sdk HTTP Client (v1 shell SDK, version 2.3.0)
#
# Paths contain {name} placeholders. Pass them as name=value arguments, e.g.
#   get-service-details id=123
# Placeholder arguments are consumed; for GET/DELETE the remaining name=value
# (or "name" "value") arguments become the query string, for POST/PUT the first
# remaining argument is the JSON body.

HITECHCLOUD_SDK_VERSION="2.3.0"
HITECHCLOUD_BASE_URL_PRODUCTION="https://api.hitechcloud.vn"
HITECHCLOUD_BASE_URL_OTE="https://ote.hitechcloud.vn"
# HITECHCLOUD_ENV=ote selects the OTE (test) environment unless HITECHCLOUD_BASE_URL is set.
if [ "${HITECHCLOUD_ENV:-}" = "ote" ]; then
    HITECHCLOUD_BASE_URL="${HITECHCLOUD_BASE_URL:-$HITECHCLOUD_BASE_URL_OTE}"
fi
HITECHCLOUD_BASE_URL="${HITECHCLOUD_BASE_URL:-$HITECHCLOUD_BASE_URL_PRODUCTION}"
HITECHCLOUD_TOKEN="${HITECHCLOUD_TOKEN:-}"
HITECHCLOUD_TIMEOUT="${HITECHCLOUD_TIMEOUT:-30}"

_hc_headers() {
    local headers=(-H "Content-Type: application/json" -H "Accept: application/json")
    [ -n "$HITECHCLOUD_TOKEN" ] && headers+=(-H "Authorization: Bearer $HITECHCLOUD_TOKEN")
    echo "${headers[@]}"
}

# _hc_power_action VALUE -> poweron|poweroff|reboot (aliases on/start, off/stop/shutdown, restart/reset)
_hc_power_action() {
    case "${1,,}" in
        poweron|on|start) echo poweron ;;
        poweroff|off|stop|shutdown) echo poweroff ;;
        reboot|restart|reset) echo reboot ;;
        *) return 1 ;;
    esac
}

# _hc_fill TEMPLATE ARGS... : sets _HC_PATH and the array _HC_REST (unused arguments).
_hc_fill() {
    local tpl="$1" path="$1"; shift
    _HC_REST=()
    local arg name value
    for arg in "$@"; do
        name="${arg%%=*}"
        if [[ "$arg" == *=* && "$name" =~ ^[A-Za-z_][A-Za-z0-9_]*$ && "$path" == *"{$name}"* ]]; then
            value="${arg#*=}"
            if [ "$name" = action ]; then
                value="$(_hc_power_action "$value")" || { echo "hitechcloud: unsupported power action '${arg#*=}' (use poweron, poweroff or reboot)" >&2; return 1; }
            fi
            path="${path//\{$name\}/$value}"
        else
            _HC_REST+=("$arg")
        fi
    done
    if [[ "$path" =~ \{([A-Za-z_][A-Za-z0-9_]*)\} ]]; then
        echo "hitechcloud: missing path parameter '${BASH_REMATCH[1]}' (pass ${BASH_REMATCH[1]}=VALUE) for $tpl" >&2
        return 1
    fi
    _HC_PATH="$path"
}

_hc_query() {
    local params="" a
    set -- "${_HC_REST[@]}"
    while [[ $# -gt 0 ]]; do
        a="$1"
        if [[ "$a" == *=* ]]; then params="${params:+${params}&}$a"; shift
        else params="${params:+${params}&}$a=${2:-}"; shift 2 || shift; fi
    done
    echo "$params"
}

hc_get() {
    _hc_fill "$@" || return 1
    local url="${HITECHCLOUD_BASE_URL}${_HC_PATH}" params
    params="$(_hc_query)"
    [ -n "$params" ] && url="${url}?${params}"
    curl -s -X GET "$url" $(_hc_headers) --max-time "$HITECHCLOUD_TIMEOUT"
}

hc_post() {
    _hc_fill "$@" || return 1
    local body="${_HC_REST[0]:-{\}}"
    curl -s -X POST "${HITECHCLOUD_BASE_URL}${_HC_PATH}" $(_hc_headers) -d "$body" --max-time "$HITECHCLOUD_TIMEOUT"
}

hc_put() {
    _hc_fill "$@" || return 1
    local body="${_HC_REST[0]:-{\}}"
    curl -s -X PUT "${HITECHCLOUD_BASE_URL}${_HC_PATH}" $(_hc_headers) -d "$body" --max-time "$HITECHCLOUD_TIMEOUT"
}

hc_delete() {
    _hc_fill "$@" || return 1
    local url="${HITECHCLOUD_BASE_URL}${_HC_PATH}" params
    params="$(_hc_query)"
    [ -n "$params" ] && url="${url}?${params}"
    curl -s -X DELETE "$url" $(_hc_headers) --max-time "$HITECHCLOUD_TIMEOUT"
}

# Endpoints that are not part of the HiTechCloud User API: fail without a request.
hc_unavailable() {
    echo "hitechcloud: $1" >&2
    return 1
}
