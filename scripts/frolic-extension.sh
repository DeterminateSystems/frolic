#!/usr/bin/env bash

_frolic_watches_changed() {
  local script="$1"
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
    [[ -f "$path" && "$path" -nt "$script" ]] && return 0
  done < <(direnv show_dump "${DIRENV_WATCHES}")

  return 1
}

_frolic_build() {
  local shell="$1"
  local script=".direnv/frolic-${shell}.sh"

  if ! has frolic; then
    log_error "frolic: 'frolic' executable not found on PATH"
    return 1
  fi

  if command frolic "$shell"; then
    if [[ ! -f "$script" ]]; then
      log_error "frolic: build succeeded but script '${script}' was not created"
      return 1
    fi
    watch_file "$script"
    # shellcheck disable=SC1090
    source "$script"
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

  local shell script profile
  for shell in "${shells[@]}"; do
    script=".direnv/frolic-${shell}.sh"
    profile=".direnv/frolic-${shell}-profile"

    if [[ -f "$script" ]]; then
      if [[ -L "$profile" && ! -e "$profile" ]]; then
        log_status "frolic: ${shell}: cached store paths were GC'd, rebuilding..."
        rm -f "$script"
        _frolic_build "$shell" || return 1
      elif _frolic_watches_changed "$script"; then
        log_status "frolic: ${shell}: watched files changed, rebuilding..."
        rm -f "$script"
        _frolic_build "$shell" || return 1
      else
        watch_file "$script"
        log_status "frolic: ${shell}: using cached dev shell"
        # shellcheck disable=SC1090
        source "$script"
      fi
    else
      log_status "frolic: ${shell}: cold path (cache missing)"
      _frolic_build "$shell" || return 1
    fi
  done
}
