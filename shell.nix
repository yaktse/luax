{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    # Rust core toolchain
    rustc
    cargo
    
    # Essential development utilities
    rustfmt
    clippy
    rust-analyzer
    
    # Common C dependencies for Rust crates
    pkg-config
    openssl
  ];

  # Fixes issues with rust-analyzer not finding the standard library
  RUST_SRC_PATH = pkgs.rustPlatform.rustLibSrc;

  shellHook = ''
    echo "🦀 Welcome to your Rust & Cargo development environment! 🦀"
    echo "Rust version: $(rustc --version)"
    echo "Cargo version: $(cargo --version)"
  '';
}
