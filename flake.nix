{
  description = "Frolic";

  inputs = {
    nixpkgs.url = "https://flakehub.com/f/NixOS/nixpkgs/0.1";
    fenix = {
      url = "https://flakehub.com/f/nix-community/fenix/0.1";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "https://flakehub.com/f/ipetkov/crane/0";
  };

  outputs =
    { self, ... }@inputs:

    let
      inherit (inputs.nixpkgs) lib;

      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];

      forEachSupportedSystem =
        f:
        lib.genAttrs supportedSystems (
          system:
          f {
            inherit system;
            pkgs = import inputs.nixpkgs {
              inherit system;
              overlays = [ self.overlays.default ];
            };
          }
        );

      lastModifiedDate = self.lastModifiedDate or self.lastModified or "19700101";
      version = "${builtins.substring 0 8 lastModifiedDate}-${self.shortRev or "dirty"}";
      meta = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package;
    in
    {
      devShells = forEachSupportedSystem (
        { pkgs, ... }:
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              rustToolchain
            ];

            env.RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
          };

          ci = pkgs.mkShell {
            packages = [ pkgs.ponysay ];
          };
        }
      );

      packages = forEachSupportedSystem (
        { pkgs, system }:
        {
          default = self.packages.${system}.frolic;
          inherit (pkgs) frolic;
        }
      );

      formatter = forEachSupportedSystem ({ pkgs, ... }: pkgs.nixfmt);

      overlays.default =
        final: prev:
        let
          inherit (prev.stdenv.hostPlatform) system;

          rustToolchain =
            with inputs.fenix.packages.${system};
            combine (
              with stable;
              [
                cargo
                clippy
                rustc
                rustfmt
                rust-src
              ]
            );

          frolic = ((inputs.crane.mkLib final).overrideToolchain rustToolchain).buildPackage ({
            pname = meta.name;
            inherit (meta) version;
            src = builtins.path {
              name = "frolic-source";
              path = ./.;
            };
          });
        in
        {
          inherit frolic rustToolchain;
        };
    };
}
