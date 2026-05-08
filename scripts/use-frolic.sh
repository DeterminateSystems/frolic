#!/usr/env bash

use_frolic() {
  if ! has frolic; then
    log_status "frolic: 'frolic' binary not on PATH; falling back to 'use flake'"
    watch_file flake.nix flake.lock
    use flake
    return
  fi

  watch_file flake.nix flake.lock

  local cache=".direnv/frolic.sh"
  local stamp=".direnv/frolic.stamp"

  if [[ -f "$cache" ]]; then
    [[ -f "$stamp" ]] && watch_file "$stamp"
    log_status "frolic: using cached dev shell"
    source "$cache"
  else
    log_error "frolic: cold path (cache missing or stale)"
    frolic build
    use flake
  fi
}
