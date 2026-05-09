#!/usr/bin/env bash

frolic() {
  local shell="${1:-default}"
  local cache=".direnv/frolic-${shell}.sh"
  local stamp=".direnv/frolic-${shell}.stamp"
  local profile=".direnv/frolic-${shell}-profile"

  if [[ -f "$cache" ]]; then
    [[ -f "$stamp" ]] && watch_file "$stamp"
    log_status "frolic: using cached dev shell"
    # shellcheck disable=SC1090
    source "${cache}"
    return
  fi

  if [[ ! -f "flake.nix" ]]; then
    log_status "frolic: no flake.nix in $PWD"
    return 1
  fi

  log_status "frolic: building..."

  local canon git_root flake_ref
  canon=$(pwd -P)
  git_root=$(git -C "$canon" rev-parse --show-toplevel 2>/dev/null)

  if [[ -n "$git_root" && "$git_root" != "$canon" ]]; then
    flake_ref="path:${git_root}?dir=${canon#"$git_root/"}#${shell}"
  else
    flake_ref="path:${canon}#${shell}"
  fi

  mkdir -p .direnv

  local tmp="${cache}.tmp"
  if nix print-dev-env --profile "$profile" "$flake_ref" > "$tmp"; then
    mv "$tmp" "$cache"
    touch "$stamp"
    watch_file "$stamp"
    # shellcheck disable=SC1090
    source "$cache"
  else
    rm -f "$tmp"
    log_status "frolic: nix print-dev-env failed"
    return 1
  fi
}
