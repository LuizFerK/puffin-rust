{
  description = "Puffin - database query app built with GPUI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
          ];
        };

        nativeBuildInputs = with pkgs; [
          rustToolchain
          pkg-config
          cmake
          cargo-watch
        ];

        buildInputs = with pkgs; [
          # X11
          libx11
          libxcursor
          libxrandr
          libxi
          libxcb
          libxtst
          libxkbfile

          # Wayland
          wayland
          wayland-protocols
          libxkbcommon

          # Graphics / Vulkan
          vulkan-loader
          vulkan-headers
          mesa

          # Audio
          alsa-lib

          # Fonts / Text
          fontconfig
          freetype
          jetbrains-mono

          # Other
          openssl
          zlib
          libgit2

          # PostgreSQL LSP — provides `postgres_lsp` or `postgrestools` binary
          postgres-language-server
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          inherit nativeBuildInputs buildInputs;

          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/src";
          FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.jetbrains-mono ]; };

          shellHook = ''
            echo "Puffin dev shell ready"
            echo "Rust: $(rustc --version)"
          '';
        };
      }
    );
}
