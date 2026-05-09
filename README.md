# 🐇 Frolic

**Frolic** is a tool for materializing [Nix] dev shell scripts for lightning-fast [direnv] switches.

Using direnv and Nix development environments together is a magical combination but can sometimes be suboptimally slow due to Nix evaluation time, especially in larger repos.
Frolic provides a solution to this problem by building the Bash scripts for your dev shells, copying those scripts into the `.direnv` directory, and then running those scripts directly when you `cd` into a flake's directory.

To get started, install the CLI:

```shell
nix profile add "https://flakehub.com/f/DeterminateSystems/frolic/0.1"
```

Then make direnv aware of the [`frolic-extension.sh`](./frolic-extension.sh) script by copying it into a directory that direnv is aware of:

```shell
cp ./frolic-extension.sh "${XDG_CONFIG_HOME}/direnv/lib"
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

You can also load multiple shells:

```shell
frolic ci
frolic web
frolic db
```

## Limitations

Frolic is (hopefully) still early in its life, and in its current form it requires that you manually invalidate the cache any time you change something about your dev shell, for example adding a new package to `packages` or updating an environment variable in `env`.
To trigger a rebuild, run the Frolic CLI:

```shell
frolic
```

Then either re-enter the directory or run `direnv reload` to trigger a rebuild.

To rebuild a named shell:

```shell
frolic <name>
```

A future version might make this a bit more ✨ magical ✨.

[cache]: https://docs.determinate.systems/flakehub
[direnv]: https://direnv.net
[nix]: https://zero-to-nix.com
[resolved-store-paths]: https://docs.determinate.systems/flakehub/store-paths
