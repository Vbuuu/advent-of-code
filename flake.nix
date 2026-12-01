{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      rust-overlay,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          localSystem = system;
          inherit overlays;
        };

        rustToolchain = pkgs.pkgsBuildHost.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        nativeBuildInputs = with pkgs; [
          rustToolchain
          pkg-config
        ];
        buildInputs = with pkgs; [ openssl ];
      in
      {
        devShells.default = pkgs.mkShell {
          name = "advent-of-code";

          inherit nativeBuildInputs buildInputs;

          packages = with pkgs; [
            treefmt
            nixfmt

            (writeShellScriptBin "open-rustdoc" ''
              xdg-open ${rustToolchain}/share/doc/rust/html/index.html
            '')
          ];
        };
      }
    );
}
