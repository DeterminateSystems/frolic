#!/usr/bin/env bash

frolic() {
  local shell="${1:-default}"
  local cache=".direnv/frolic-${shell}.sh"
  local stamp=".direnv/frolic-${shell}.stamp"

  if [[ -f "$cache" ]]; then
    [[ -f "$stamp" ]] && watch_file "$stamp"
    log_status "frolic: using cached dev shell"
    # shellcheck disable=SC1090
    source "$cache"
    return
  fi

  log_status "frolic: cold path (cache missing)"
  if frolic "$shell"; then
    watch_file "$stamp"
    # shellcheck disable=SC1090
    source "$cache"
  fi
}
