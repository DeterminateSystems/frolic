# 🐇 Frolic

**Frolic** is a tool for materializing [Nix] dev shell scripts for lightning-fast [direnv] switches.

Using direnv and Nix development environments together is a magical combination but can sometimes be suboptimally slow due to Nix evaluation time, especially in larger repos.
Frolic provides a solution to this problem by building the Bash scripts for your dev shells, copying those scripts into the `.direnv` directory, and then running those scripts directly when you `cd` into a flake's directory.

To get started, install the CLI:

```shell
nix profile add "https://flakehub.com/f/lucperkins/frolic/0.1"
```

Then make direnv aware of the [`frolic-extension.sh`](./scripts/frolic-extension.sh) script by copying it into a directory that direnv is aware of:

```shell
cp ./scripts/frolic-extension.sh "${XDG_CONFIG_HOME:-$HOME/.config}/direnv/lib"
```

Now you can add the `frolic` directive to your `.envrc` files, potentially replacing any existing `use flake` directives:

```shell
# .envrc
frolic
```

With this directive in place, any time you `cd` into the flake's directory, direnv runs the materialized Bash script for the dev shell without Nix needing to evaluate anything, analogous to [resolved store paths][resolved-store-paths] in [FlakeHub Cache][cache] but applied to your local dev shells.

By default, Frolic works with the `default` dev shell output, but you can specify a different shell by name:

```shell
frolic <name>
```

You can also load multiple dev shell outputs:

```shell
frolic ci db web
```

To make Frolic auto-update when your flake changes, which we recommend, use direnv's `watch_file` directive:

```shell
watch_file flake.nix flake.lock

frolic
```

In some cases, not everyone working on your project will have Frolic set up.
In that case, you can run Frolic if available or fall back to `use flake`:

```shell
if declare -f frolic > /dev/null; then
  frolic
else
  use flake
fi
```

There's also a [Home Manager][home-manager] module:

```nix
# flake inputs
inputs.frolic.url = "https://flakehub.com/f/lucperkins/frolic/0.1";

# home manager configuration
modules = [
  inputs.frolic.homeModules.default
];
```

[cache]: https://docs.determinate.systems/flakehub
[direnv]: https://direnv.net
[home-manager]: https://github.com/nix-community/home-manager
[nix]: https://zero-to-nix.com
[resolved-store-paths]: https://docs.determinate.systems/flakehub/store-paths
