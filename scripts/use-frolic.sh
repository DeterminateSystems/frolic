#!/usr/env bash

use_frolic() {
  if ! has frolic; then
    log_status "frolic: 'frolic' binary not on PATH; falling back to 'use flake'"
    return
  fi

  local name="${1:-}"
  local suffix="${name:+-${name}}"
  local cache=".direnv/frolic${suffix}.sh"
  local stamp=".direnv/frolic${suffix}.stamp"

  if [[ -f "$cache" ]]; then
    [[ -f "$stamp" ]] && watch_file "$stamp"
    log_status "frolic: using cached dev shell"
    source "$cache"
  else
    log_status "frolic: cold path (cache missing)"
    local build_args=()
    [[ -n "$name" ]] && build_args+=(--shell "$name")
    if frolic build "${build_args[@]}"; then
      watch_file "$stamp"
      source "$cache"
    fi
  fi
}
