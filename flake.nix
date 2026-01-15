{
  description = "HuggingFace Dataset Validator with Parquet Lattice Analysis";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
        };
        
      in {
        packages = {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "hf-dataset-validator";
            version = "0.1.0";
            src = ./.;
            
            cargoLock = {
              lockFile = ./Cargo.lock;
            };
            
            nativeBuildInputs = with pkgs; [
              pkg-config
              rustToolchain
            ];
            
            buildInputs = with pkgs; [
              openssl
            ];
            
            # Build all binaries
            cargoBuildFlags = [ "--bins" ];
            
            # Skip tests for now (doctests have example code)
            doCheck = false;
            
            meta = with pkgs.lib; {
              description = "HuggingFace dataset validator with parquet lattice analysis";
              homepage = "https://github.com/solfunmeme/hf-dataset-validator-rust";
              license = licenses.agpl3Only;
            };
          };
        };
        
        apps = {
          default = {
            type = "app";
            program = "${self.packages.${system}.default}/bin/lattice";
          };
          
          lattice = {
            type = "app";
            program = "${self.packages.${system}.default}/bin/lattice";
          };
          
          hf-validator = {
            type = "app";
            program = "${self.packages.${system}.default}/bin/hf-validator";
          };
        };
        
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            rustToolchain
            rust-analyzer
            cargo
            pkg-config
            openssl
            linuxPackages.perf
          ];
          
          shellHook = ''
            echo "🔬 HF Dataset Validator Development Environment"
            echo ""
            echo "Available commands:"
            echo "  cargo build --bins"
            echo "  cargo run --bin lattice -- --help"
            echo "  cargo run --bin hf-validator"
            echo ""
            echo "Lattice commands:"
            echo "  cargo run --bin lattice build <source> --output <dir>"
            echo "  cargo run --bin lattice query '<sql>'"
            echo "  cargo run --bin lattice show-schema <file.parquet>"
            echo ""
          '';
        };
      }
    );
}
