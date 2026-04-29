{
  description = "Frolic";

  inputs.nixpkgs.url = "https://flakehub.com/f/NixOS/nixpkgs/0.1";

  outputs =
    { self, ... }@inputs:
    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];

      forEachSupportedSystem =
        f:
        inputs.nixpkgs.lib.genAttrs supportedSystems (
          system:
          f {
            pkgs = import inputs.nixpkgs {
              inherit system;
            };
          }
        );
    in
    {
      devShells = forEachSupportedSystem (
        { pkgs }:
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo
              rustc
              clippy
              rustfmt
              rust-analyzer
              shellcheck
            ];

            env.RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
          };
        }
      );

      packages = forEachSupportedSystem (
        { pkgs }:
        {
          default =
            let
              meta = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package;
            in
            pkgs.rustPlatform.buildRustPackage {
              inherit (meta) name version;
              src = builtins.path {
                path = self;
              };
              cargoLock.lockFile = ./Cargo.lock;

              meta.mainProgram = meta.name;
            };
        }
      );

      formatter = forEachSupportedSystem ({ pkgs, ... }: pkgs.nixfmt);

      homeModules = {
        default = self.homeModules.frolic;
        frolic = import ./modules/home-manager {
          inherit (self) packages;
          direnvLibScript = "${self}/scripts/use-frolic.sh";
        };
      };
    };
}
