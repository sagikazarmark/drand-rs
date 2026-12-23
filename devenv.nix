{ lib, pkgs, ... }:

{
  imports = [ ./demo/_devenv.nix ];

  dotenv.enable = true;

  # The snippet highlighter (arborium) needs a wasm-capable clang.
  env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";

  # The end-to-end tests launch their own server.
  env.RESTATE_SERVER_BIN = lib.getExe' pkgs.restate-bin "restate-server";

  packages = with pkgs; [
    just
    jq

    cargo-audit
    cargo-deny
    cargo-hack
    cargo-release
    cargo-watch

    # reqwest's native-tls backend on Linux.
    openssl
    pkg-config
  ];

  languages = {
    rust = {
      enable = true;
      channel = "stable";

      wasm.enable = true;
      lld.enable = true;
    };
  };
}
