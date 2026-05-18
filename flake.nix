{
  description = "Frolic";

  inputs.nixpkgs.url = "https://flakehub.com/f/NixOS/nixpkgs/0.1";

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
            pkgs = import inputs.nixpkgs { inherit system; };
          }
        );
    in
    {
      devShells = forEachSupportedSystem (
        { pkgs, ... }:
        {
          default = pkgs.mkShellNoCC {
            packages = with pkgs; [ shellcheck ];
          };

          ci = pkgs.mkShellNoCC { packages = [ pkgs.curl ]; };
        }
      );

      packages = forEachSupportedSystem (
        { pkgs, system }:
        {
          default = self.packages.${system}.frolic;
          frolic = pkgs.writeShellApplication {
            name = "frolic";
            text = builtins.readFile ./scripts/frolic.sh;
          };
        }
      );

      homeModules = {
        default = self.homeModules.frolic;
        frolic = import ./modules/home-manager {
          inherit (self) packages;
        };
      };

      formatter = forEachSupportedSystem ({ pkgs, ... }: pkgs.nixfmt);
    };
}
