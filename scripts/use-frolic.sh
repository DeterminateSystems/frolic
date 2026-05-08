#!/usr/env bash

use_frolic() {
  if ! has frolic; then
    log_status "frolic: 'frolic' binary not on PATH; falling back to 'use flake'"
    return
  fi

  local cache=".direnv/frolic.sh"
  local stamp=".direnv/frolic.stamp"

  if [[ -f "$cache" ]]; then
    [[ -f "$stamp" ]] && watch_file "$stamp"
    log_status "frolic: using cached dev shell"
    source "$cache"
  else
    log_status "frolic: cold path (cache missing)"
    if frolic build; then
      watch_file "$stamp"
      source "$cache"
    fi
  fi
}
