#!/usr/bin/env bash

_frolic_watches_changed() {
  local cache="$1"
  [[ -z "${DIRENV_WATCHES:-}" ]] && return 1

  local line path
  local regex='"[Pp]ath": "(.+)"$'
  while IFS= read -r line; do
    [[ $line =~ $regex ]] || continue
    path="${BASH_REMATCH[1]}"
    [[ $path == "${XDG_DATA_HOME:-$HOME/.local/share}/direnv/allow/"* ]] && continue
    [[ $path == "${XDG_DATA_HOME:-$HOME/.local/share}/direnv/deny/"* ]] && continue
    # shellcheck disable=SC2059
    path=$(printf "$path")
    [[ -f "$path" && "$path" -nt "$cache" ]] && return 0
  done < <(direnv show_dump "${DIRENV_WATCHES}")

  return 1
}

_frolic_build() {
  local shell="$1"
  local cache=".direnv/frolic-${shell}.sh"

  if ! has frolic; then
    log_error "frolic: 'frolic' executable not found on PATH"
    return 1
  fi

  if command frolic "$shell"; then
    if [[ ! -f "$cache" ]]; then
      log_error "frolic: build succeeded but cache '${cache}' was not created"
      return 1
    fi
    watch_file "$cache"
    # shellcheck disable=SC1090
    source "$cache"
  else
    log_error "frolic: failed to build shell '${shell}'"
    return 1
  fi
}

frolic() {
  local -a shells
  if [[ $# -eq 0 ]]; then
    shells=(default)
  else
    shells=("$@")
  fi

  local shell cache profile
  for shell in "${shells[@]}"; do
    cache=".direnv/frolic-${shell}.sh"
    profile=".direnv/frolic-${shell}-profile"

    if [[ -f "$cache" ]]; then
      if [[ -L "$profile" && ! -e "$profile" ]]; then
        log_status "frolic: ${shell}: cached store paths were GC'd, rebuilding..."
        rm -f "$cache"
        _frolic_build "$shell"
      elif _frolic_watches_changed "$cache"; then
        log_status "frolic: ${shell}: watched files changed, rebuilding..."
        rm -f "$cache"
        _frolic_build "$shell"
      else
        watch_file "$cache"
        log_status "frolic: ${shell}: using cached dev shell"
        # shellcheck disable=SC1090
        source "$cache"
      fi
    else
      log_status "frolic: ${shell}: cold path (cache missing)"
      _frolic_build "$shell"
    fi
  done
}
