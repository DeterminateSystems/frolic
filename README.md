# 🐇 Frolic

**Frolic** is a tool for materializing Nix dev shell scripts for lightning-fast [direnv] switches.

Using direnv and Nix development environments together is a magical combination but can sometimes be suboptimally slow due to Nix evaluation time, especially in larger repos.
Frolic provides a solution to this problem by building the Bash scripts for your dev shells, keeping the paths to those scripts in a JSON index, and running those scripts directly when you `cd` into a flake's directory.

To get started, install the CLI:

```shell
nix profile add
```

Then make direnv aware of the [`use-frolic.sh`](./scripts/use-frolic.sh) script, potentially by copying it into a directory that direnv is aware of:

```shell
cp ./scripts/use-frolic.sh "${XDG_CONFIG_HOME}/direnv/lib"
```

Now you can add the `use frolic` directive to your `.envrc` files, potentially replacing `use flake` directives:

```shell
use frolic
```

With this directive in place, any time you `cd` into the flake's directory, direnv runs the materialized Bash script for the dev shell without Nix needing to evaluate anything, analogous to [resolved store paths][resolved-store-paths] in [FlakeHub Cache][cache] but applied to your local dev shells.
All of it is backed by a single JSON file at `${XDG_STATE_HOME}/frolic/index.json`.

You can also use Frolic to "pre-warm" a directory using the `build` command:

```shell
frolic build /path/to/flake
```

If you add the `use frolic` directive to the `.envrc` in that flake and `cd` in, the required Bash script will already be built, indexed, and directly runnable.

Another option is to run the Frolic daemon, which keeps a registry of all known projects:

```shell
frolic daemon
```

With the daemon running, Bash scripts for dev shells are automatically materialized and indexed.
Flakes are automatically registered when you apply a `use frolic` directive or run `frolic build`.

If you ever need to force-rebuild/index a Bash script:

```shell
frolic refresh /path/to/flake
```

## Limitations

In its current form, Frolic only works with the `default` dev shell output in flakes and only watches `flake.nix` and `flake.lock`.

[cache]: https://docs.determinate.systems/flakehub
[direnv]: https://direnv.net
[resolved-store-paths]: https://docs.determinate.systems/flakehub/store-paths

