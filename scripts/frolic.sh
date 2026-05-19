shell="${1:-default}"
direnv_dir="${DIRENV_DIR:-.direnv}"
cache="${direnv_dir}/frolic-${shell}.sh"
stamp="${direnv_dir}/frolic-${shell}.stamp"
profile="${direnv_dir}/frolic-${shell}-profile"

if [[ ! -f "flake.nix" ]]; then
  echo "frolic: no flake.nix in $PWD" >&2
  exit 1
fi

echo "frolic: building ${shell}..." >&2

canon=$(pwd -P)
git_root=$(git -C "$canon" rev-parse --show-toplevel 2>/dev/null || true)

if [[ -n "$git_root" && "$git_root" != "$canon" ]]; then
  flake_ref="path:${git_root}?dir=${canon#"$git_root/"}#${shell}"
else
  flake_ref="path:${canon}#${shell}"
fi

mkdir -p "${direnv_dir}"

tmp="$(mktemp "${direnv_dir}/frolic-${shell}.tmp.XXXXXX")"
trap 'rm -f "$tmp"' EXIT

if nix print-dev-env --profile "$profile" "$flake_ref" > "$tmp"; then
  mv "$tmp" "$cache"
  touch "$stamp"
  echo "frolic: cached -> $cache" >&2
else
  echo "frolic: nix print-dev-env failed" >&2
  exit 1
fi

trap - EXIT
