#!/usr/bin/env bash

frolic() {
  local shell="${1:-default}"
  local cache=".direnv/frolic-${shell}.sh"
  local stamp=".direnv/frolic-${shell}.stamp"
  local profile=".direnv/frolic-${shell}-profile"

  if [[ -f "$cache" ]]; then
    if [[ -L "$profile" && ! -e "$profile" ]]; then
      log_status "frolic: cached store paths were GC'd, rebuilding..."
      rm -f "$cache" "$stamp"
    else
      [[ -f "$stamp" ]] && watch_file "$stamp"
      log_status "frolic: using cached dev shell"
      # shellcheck disable=SC1090
      source "$cache"
      return
    fi
  fi

  if ! has frolic; then
    log_error "frolic: 'frolic' executable not found on PATH"
    return 1
  fi

  log_status "frolic: cold path (cache missing)"

  if command frolic "$shell"; then
    watch_file "$stamp"
    # shellcheck disable=SC1090
    source "$cache"
  else
    log_error "frolic: failed to build shell '${shell}'"
    return 1
  fi
}
