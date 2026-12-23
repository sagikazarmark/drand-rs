{ pkgs, ... }:

{
  imports = [ ./demo/_devenv.nix ];

  dotenv.enable = true;

  # The snippet highlighter (arborium) needs a wasm-capable clang.
  env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";

  packages = with pkgs; [
    just
    jq

    cargo-audit
    cargo-deny
    cargo-dist
    cargo-hack
    cargo-release
    cargo-watch
  ];

  languages = {
    rust = {
      enable = true;
      channel = "stable";
      targets = [ "wasm32-unknown-unknown" ];
      lld.enable = true;
    };
  };
}
