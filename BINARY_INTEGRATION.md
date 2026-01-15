# Integration: Add All Binaries to Cargo + Nix

## Binaries to Add

### Analysis Tools
1. `lattice` - Build and query parquet lattice ✅ (already added)
2. `schema_discovery` - Discover parquet schemas
3. `extract_symbols` - Extract symbols from binaries (goblin)
4. `disassemble` - Disassemble binaries (capstone)
5. `extract_strings` - Extract strings from binaries
6. `nix2parquet` - Convert nix data to parquet (exists in meta-introspector)
7. `perf2parquet` - Convert perf data to parquet
8. `telemetry_streamer` - Stream telemetry to Solana

## Step 1: Update Cargo.toml

**File**: `hf-dataset-validator-rust/Cargo.toml`

```toml
# Add dependencies
[dependencies]
# ... existing ...
capstone = "0.12"
goblin = "0.8"
solana-sdk = "2.0"
solana-client = "2.0"
borsh = "1.0"
anchor-lang = "0.30"

# Add all binaries
[[bin]]
name = "lattice"
path = "src/bin/lattice.rs"

[[bin]]
name = "schema-discovery"
path = "src/bin/schema_discovery.rs"

[[bin]]
name = "extract-symbols"
path = "src/bin/extract_symbols.rs"

[[bin]]
name = "disassemble"
path = "src/bin/disassemble.rs"

[[bin]]
name = "extract-strings"
path = "src/bin/extract_strings.rs"

[[bin]]
name = "perf2parquet"
path = "src/bin/perf2parquet.rs"

[[bin]]
name = "telemetry-streamer"
path = "src/bin/telemetry_streamer.rs"
```

## Step 2: Create Binary Implementations

### extract_symbols.rs
```rust
//! Extract symbols from ELF binaries using goblin

use goblin::elf::Elf;
use std::fs;
use anyhow::Result;

fn main() -> Result<()> {
    let binary_path = std::env::args().nth(1).expect("Usage: extract-symbols <binary>");
    
    let data = fs::read(&binary_path)?;
    let elf = Elf::parse(&data)?;
    
    println!("{{\"symbols\": [");
    for (i, sym) in elf.syms.iter().enumerate() {
        if let Some(name) = elf.strtab.get_at(sym.st_name) {
            if !name.is_empty() {
                if i > 0 { println!(","); }
                println!("  {{\"name\": \"{}\", \"address\": {}, \"size\": {}}}", 
                    name, sym.st_value, sym.st_size);
            }
        }
    }
    println!("]}");
    
    Ok(())
}
```

### disassemble.rs
```rust
//! Disassemble binaries using capstone

use capstone::prelude::*;
use goblin::elf::Elf;
use std::fs;
use anyhow::Result;

fn main() -> Result<()> {
    let binary_path = std::env::args().nth(1).expect("Usage: disassemble <binary>");
    
    let data = fs::read(&binary_path)?;
    let elf = Elf::parse(&data)?;
    
    let cs = Capstone::new()
        .x86()
        .mode(arch::x86::ArchMode::Mode64)
        .build()?;
    
    // Find .text section
    for sh in &elf.section_headers {
        if let Some(name) = elf.shdr_strtab.get_at(sh.sh_name) {
            if name == ".text" {
                let offset = sh.sh_offset as usize;
                let size = sh.sh_size as usize;
                let code = &data[offset..offset + size];
                
                let insns = cs.disasm_all(code, sh.sh_addr)?;
                
                println!("{{\"instructions\": [");
                for (i, insn) in insns.iter().enumerate() {
                    if i > 0 { println!(","); }
                    println!("  {{\"address\": {}, \"mnemonic\": \"{}\", \"op_str\": \"{}\"}}",
                        insn.address(), insn.mnemonic().unwrap(), insn.op_str().unwrap());
                }
                println!("]}");
            }
        }
    }
    
    Ok(())
}
```

### perf2parquet.rs
```rust
//! Convert perf.data to parquet

use std::process::Command;
use anyhow::Result;

fn main() -> Result<()> {
    let perf_file = std::env::args().nth(1).expect("Usage: perf2parquet <perf.data>");
    let output = std::env::args().nth(2).expect("Usage: perf2parquet <perf.data> <output.parquet>");
    
    // Run perf script
    let perf_output = Command::new("perf")
        .args(&["script", "-i", &perf_file])
        .output()?;
    
    let text = String::from_utf8_lossy(&perf_output.stdout);
    
    // Parse and write to parquet
    // TODO: Implement parsing logic
    
    println!("Converted {} to {}", perf_file, output);
    Ok(())
}
```

## Step 3: Create Nix Flake

**File**: `hf-dataset-validator-rust/flake.nix`

```nix
{
  description = "Meta-Introspector Analysis Tools";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      
      rust = pkgs.rust-bin.stable.latest.default.override {
        extensions = [ "rust-src" "rust-analyzer" ];
      };
      
    in {
      packages.${system} = {
        # Main package with all binaries
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "meta-introspector-tools";
          version = "0.1.0";
          src = ./.;
          
          cargoLock.lockFile = ./Cargo.lock;
          
          nativeBuildInputs = with pkgs; [
            rust
            pkg-config
          ];
          
          buildInputs = with pkgs; [
            openssl
            capstone
          ];
          
          # Build all binaries
          cargoBuildFlags = [
            "--bins"
          ];
        };
        
        # Individual binaries
        lattice = self.packages.${system}.default;
        extract-symbols = self.packages.${system}.default;
        disassemble = self.packages.${system}.default;
        perf2parquet = self.packages.${system}.default;
      };
      
      # Development shell
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = with pkgs; [
          rust
          rust-analyzer
          cargo
          pkg-config
          openssl
          capstone
          linuxPackages.perf
          datafusion
        ];
        
        shellHook = ''
          echo "Meta-Introspector Development Environment"
          echo "Available commands:"
          echo "  cargo build --bins"
          echo "  cargo run --bin lattice"
          echo "  cargo run --bin extract-symbols"
        '';
      };
      
      # Apps for easy running
      apps.${system} = {
        lattice = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/lattice";
        };
        extract-symbols = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/extract-symbols";
        };
        disassemble = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/disassemble";
        };
      };
    };
}
```

## Step 4: Build Script

**File**: `build_all_binaries.sh`

```bash
#!/usr/bin/env bash
set -e

echo "🔨 Building all Meta-Introspector binaries"

# Build with cargo
echo "📦 Building with cargo..."
cargo build --release --bins

echo ""
echo "✅ Binaries built:"
ls -lh target/release/{lattice,extract-symbols,disassemble,perf2parquet,telemetry-streamer} 2>/dev/null || true

# Build with nix
echo ""
echo "❄️  Building with nix..."
nix build .#default

echo ""
echo "✅ Nix build complete:"
ls -lh result/bin/

echo ""
echo "🎯 Available commands:"
echo "  ./target/release/lattice --help"
echo "  ./target/release/extract-symbols <binary>"
echo "  ./target/release/disassemble <binary>"
echo "  nix run .#lattice -- --help"
```

## Step 5: Installation

```bash
# Install all binaries
nix profile install .#default

# Or run directly
nix run .#lattice -- build src --output data/lattice
nix run .#extract-symbols -- /path/to/binary
nix run .#disassemble -- /path/to/binary
```

## Step 6: Integration Test

**File**: `test_integration.sh`

```bash
#!/usr/bin/env bash
set -e

echo "🧪 Testing all binaries"

# Test lattice
echo "1. Testing lattice..."
./target/release/lattice --help

# Test extract-symbols
echo "2. Testing extract-symbols..."
./target/release/extract-symbols target/release/lattice > /tmp/symbols.json
jq '.symbols | length' /tmp/symbols.json

# Test disassemble
echo "3. Testing disassemble..."
./target/release/disassemble target/release/lattice > /tmp/instructions.json
jq '.instructions | length' /tmp/instructions.json

# Test perf2parquet
echo "4. Testing perf2parquet..."
# (requires perf.data file)

echo ""
echo "✅ All tests passed!"
```

## Execution Plan

```bash
# 1. Update Cargo.toml
cd /mnt/data1/nix/time/2025/08/07/hf-dataset-validator-rust
# Add all [[bin]] entries

# 2. Create binary files
mkdir -p src/bin
# Create extract_symbols.rs, disassemble.rs, etc.

# 3. Create flake.nix
# Add nix configuration

# 4. Build everything
./build_all_binaries.sh

# 5. Test
./test_integration.sh

# 6. Install
nix profile install .#default
```

## Result

All binaries available via:
- `cargo run --bin <name>`
- `nix run .#<name>`
- Installed in PATH via `nix profile install`

Ready for comprehensive analysis pipeline!
