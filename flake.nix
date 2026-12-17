{
  inputs = {
    nixpkgs.url = github:NixOS/nixpkgs;

    # cargo-expand 1.0.127
    nixpkgs-expand.url = github:NixOS/nixpkgs/e1392806f64102b244ef1b33bfa16d251381f2ee;

    flake-compat.url = "https://flakehub.com/f/edolstra/flake-compat/1.tar.gz";
    flake-utils.url = "github:numtide/flake-utils";
  };
  outputs = { self, nixpkgs, nixpkgs-expand, flake-compat, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        pkgs-expand = import nixpkgs-expand { inherit system; };
        manifest = (pkgs.lib.importTOML ./Cargo.toml).package;
        aoclib-rs = pkgs.rustPlatform.buildRustPackage {
          pname = manifest.name;
          version = manifest.version;
          src = builtins.path { path = ./.; name = "aoclib-rs"; };

          cargoLock = { lockFile = ./Cargo.lock; };
        };
        aoclib-rs-shell = pkgs.mkShell {
          inputsFrom = [ aoclib-rs ];
          packages = with pkgs; [
            pkgs-expand.cargo-expand
            clippy
            rustfmt
          ];
        };
      in
      {
        packages = {
          inherit aoclib-rs;
          default = aoclib-rs;
        };
        devShells = {
          inherit aoclib-rs-shell;
          default = aoclib-rs-shell;
        };
      }
    );
}
