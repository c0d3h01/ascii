{
  description = "Rust environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    self,
    nixpkgs,
    flake-utils,
    rust-overlay,
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      overlays = [(import rust-overlay)];
      pkgs = import nixpkgs {
        inherit system overlays;
      };

      # Rust toolchain
      rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        extensions = [
          "rust-src"
          "rust-analyzer"
          "clippy"
          "rustfmt"
        ];
        # targets = [
        #   "x86_64-unknown-linux-gnu"
        # ];
      };

      # Development dependencies
      buildInputs = with pkgs;
        [
          # Core Rust toolchain
          rustToolchain

          # Build tools
          cargo-watch # Auto-reload on file changes
          cargo-edit # Manage dependencies from CLI
          cargo-expand # Expand macros
          cargo-outdated # Check for outdated dependencies
          cargo-audit # Security audit
          cargo-tarpaulin # Code coverage
          cargo-deny # Dependency license/vulnerability checking
          cargo-nextest # Next-generation test runner
          cargo-machete # Remove unused dependencies
          cargo-udeps # Find unused dependencies

          # Performance and profiling
          cargo-flamegraph # Flame graph profiler
          cargo-bloat # Binary size profiler
          valgrind # Memory debugging
          heaptrack # Heap profiler

          # Utilities
          just
          bacon
        ]
        ++ lib.optionals stdenv.isLinux [
          # Linux-specific packages
          gdb
          strace
          ltrace
          lld
          clang
        ]
        ++ lib.optionals stdenv.isDarwin [
          # macOS-specific packages
          darwin.apple_sdk.frameworks.Security
          darwin.apple_sdk.frameworks.SystemConfiguration
        ];

      # Native build inputs (system libraries)
      nativeBuildInputs = with pkgs; [
        cmake
        gcc
        llvmPackages.clang
        llvmPackages.llvm
      ];
    in {
      # Development shell
      devShells.default = pkgs.mkShell {
        inherit buildInputs nativeBuildInputs;

        # Environment variables
        shellHook = ''
          echo "Rust version: $(rustc --version)"
          echo "Cargo version: $(cargo --version)"

          # Set up environment
          export RUST_BACKTRACE=1
          export RUST_LOG=debug
        '';
      };

      # Formatter for the flake itself
      formatter = pkgs.nixpkgs-fmt;

      packages = {
      };
    });
}
