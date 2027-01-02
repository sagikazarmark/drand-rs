{ config, pkgs }:

let
  common = {
    src = pkgs.lib.fileset.toSource {
      root = ../.;
      fileset = pkgs.lib.fileset.unions [
        ../Cargo.lock
        ../Cargo.toml
        ../README.md
        ../crates
        ./Cargo.lock
        ./Cargo.toml
        ./Dioxus.toml
        ./README.md
        ./assets
        ./package-lock.json
        ./package.json
        ./index.html
        ./src
        ./style.css
      ];
    };
    env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
    cargoRoot = "demo";
  };
  modules = pkgs.importNpmLock.buildNodeModules {
    npmRoot = ./.;
    inherit (pkgs) nodejs;
    derivationArgs.npmFlags = [ "--ignore-scripts" ];
  };
  web = config.dioxus.import ./. (common // {
    buildAndTestSubdir = "demo";
    dxFlags = [ "--locked" "--debug-symbols" "false" ];
    preBuild = ''
      pushd demo
      ln -s ${modules}/node_modules node_modules
      node_modules/.bin/tailwindcss -i style.css -o assets/style.css --minify
      popd
    '';
  });
in
web
