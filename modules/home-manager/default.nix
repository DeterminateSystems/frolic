{ packages, direnvLibScript }:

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
    enable = lib.mkEnableOption "frolic, a tool for materializing Nix dev shell scripts for lightning-fast direnv switches";

    package = lib.mkOption {
      type = lib.types.package;
      default = packages.${pkgs.stdenv.hostPlatform.system}.default;
      defaultText = lib.literalExpression "frolic";
      description = "The frolic package to use.";
    };

    enableDaemon = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Run the frolic daemon as a user service (systemd on Linux, launchd on macOS).";
    };
  };

  config = lib.mkIf cfg.enable {
    home.packages = [ cfg.package ];

    xdg.configFile."direnv/lib/use-frolic.sh".source = direnvLibScript;

    systemd.user.services.frolicd = lib.mkIf (cfg.enableDaemon && pkgs.stdenv.isLinux) {
      Unit = {
        Description = "Frolic dev shell cache daemon";
        After = [ "default.target" ];
      };
      Service = {
        ExecStart = "${lib.getExe cfg.package} daemon";
        Restart = "on-failure";
      };
      Install = {
        WantedBy = [ "default.target" ];
      };
    };

    launchd.agents.frolicd = lib.mkIf (cfg.enableDaemon && pkgs.stdenv.isDarwin) {
      enable = true;
      config = {
        Label = "systems.determinate.frolic.daemon";
        ProgramArguments = [
          (lib.getExe cfg.package)
          "daemon"
        ];
        RunAtLoad = true;
        KeepAlive = true;
      };
    };
  };
}
