#!/usr/bin/env bash

use_frolic() {
  if ! has frolic; then
    log_status "frolic: 'frolic' binary not on PATH; falling back to 'use flake'"
    use flake
    return
  fi

  local cache
  if ! cache=$(frolic load 2>/dev/null) || [[ -z "$cache" || ! -f "$cache" ]]; then
    log_error "frolic: cold path (cache missing or stale)"
    frolic build || { use flake; return; }
    cache=$(frolic load 2>/dev/null) || { use flake; return; }
  fi

  local stamp="${cache%.sh}.stamp"
  [[ -f "$stamp" ]] && watch_file "$stamp"
  log_status "frolic: using cached dev shell"
  source "$cache"
}
