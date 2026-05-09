# 🐇 Frolic

**Frolic** is a tool for materializing [Nix] dev shell scripts for lightning-fast [direnv] switches.

Using direnv and Nix development environments together is a magical combination but can sometimes be suboptimally slow due to Nix evaluation time, especially in larger repos.
Frolic provides a solution to this problem by building the Bash scripts for your dev shells, copying those scripts into the `.direnv` directory, and then running those scripts directly when you `cd` into a flake's directory.

To get started, make direnv aware of the [`use-frolic.sh`](./scripts/use-frolic.sh) script by copying it into a directory that direnv is aware of:

```shell
cp ./frolic.sh "${XDG_CONFIG_HOME}/direnv/lib"
```

Now you can add the `use frolic` directive to your `.envrc` files, potentially replacing `use flake` directives:

```shell
use frolic
```

With this directive in place, any time you `cd` into the flake's directory, direnv runs the materialized Bash script for the dev shell without Nix needing to evaluate anything, analogous to [resolved store paths][resolved-store-paths] in [FlakeHub Cache][cache] but applied to your local dev shells.

If you add the `use frolic` directive to the `.envrc` in that flake and `cd` in, the required Bash script will already be built, stored in `.direnv`, and directly runnable.

By default, `use frolic` works with the `default` dev shell output, but you can specify a different one:

```shell
use frolic ci
```

You can also load multiple shells:

```shell
use frolic
use frolic web
use frolic db
```

## Limitations

Frolic is (hopefully) still early in its life, and in its current form it requires that you manually invalidate the cache any time you change something about your dev shell, for example if you add a new package to `packages` or update an environment variable in `env`.
Delete the relevant cache file and re-enter the directory or run `direnv reload` to trigger a rebuild:

```shell
rm .direnv/frolic-default.sh
```

Or for a named shell:

```shell
rm .direnv/frolic-ci.sh
```

A future version might make this a bit more ✨ magical ✨.

[cache]: https://docs.determinate.systems/flakehub
[direnv]: https://direnv.net
[nix]: https://zero-to-nix.com
[resolved-store-paths]: https://docs.determinate.systems/flakehub/store-paths
