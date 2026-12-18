{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
    in {
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = [ pkgs.rustc pkgs.cargo pkgs.rustfmt pkgs.clippy pkgs.rust-analyzer pkgs.cargo-edit pkgs.cargo-watch pkgs.clang ];
      };
      
      packages.x86_64-linux.default = pkgs.rustPlatform.buildRustPackage {
        pname = "codects-chess-rs";
	version = "0.1.0";
	src = ./.;
	cargoLock.lockFile = ./Cargo.lock;
      };
    };
}
