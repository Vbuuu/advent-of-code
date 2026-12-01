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
        manifest = pkgs.lib.importTOML ./Cargo.toml;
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
          name = manifest.package.name;

          inherit nativeBuildInputs buildInputs;

          packages = with pkgs; [
            treefmt
            nixfmt
          ];
        };
      }
    );
}
