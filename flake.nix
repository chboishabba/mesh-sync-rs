{
  description = "mesh-sync — Rust mesh log sync service";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    naersk.url = "github:nix-community/naersk";
  };
  outputs = { self, nixpkgs, naersk }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      pkgsMusl = import nixpkgs { inherit system; crossSystem = { config = "x86_64-unknown-linux-musl"; }; };
      naerskLib = naersk.lib.${system};
    in {
      packages.${system} = rec {
        mesh-sync = naerskLib.buildPackage {
          pname = "mesh-sync";
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ openssl ];
        };
        static = naerskLib.buildPackage {
          pname = "mesh-sync-static";
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs.pkgsStatic; [ openssl ];
          CARGO_BUILD_TARGET = "x86_64-unknown-linux-musl";
          CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static";
        };
        default = mesh-sync;
      };
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [ cargo rustc pkg-config openssl ];
      };
    };
}
