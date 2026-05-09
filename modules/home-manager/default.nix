{ packages }:

{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.programs.frolic;
in
{
  options.programs.frolic = {
    enable = lib.mkEnableOption "Frolic: a tool for materializing Nix dev shell scripts for lightning-fast direnv switches";

    package = lib.mkOption {
      type = lib.types.package;
      default = packages.${pkgs.stdenv.hostPlatform.system}.default;
      defaultText = lib.literalExpression "frolic";
      description = "The frolic executable";
    };
  };

  config = lib.mkIf cfg.enable {
    home.packages = [ cfg.package ];

    xdg.configFile."direnv/lib/frolic-extension.sh".source =
      builtins.readFile ../../frolic-extension.sh;
  };
}
