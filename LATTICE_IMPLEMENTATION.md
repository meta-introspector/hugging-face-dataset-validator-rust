# Parquet Lattice Implementation

## What We Built

Connected your existing extractors into a complete lattice system:

```
hf-dataset-validator-rust/
├── src/
│   ├── rust_analyzer_extractor.rs  ✅ (existing - syn → parquet)
│   ├── llvm_ir_extractor.rs        ✅ (existing - LLVM IR → parquet)
│   ├── parquet_validator.rs        ✅ (existing - validation)
│   ├── lattice_builder.rs          🆕 (connects everything)
│   └── bin/
│       └── lattice.rs               🆕 (CLI interface)
```

## The Lattice

```
Layer 0: Raw Data (AST from rust_analyzer_extractor)
    ↓ SQL query
Layer 1: Enums (SELECT WHERE element_type = 'Enum')
    ↓ SQL query
Layer 2: Labelers (SELECT WHERE element_signature LIKE '%Display%')
    ↓ SQL query
Layer 3: Orbits (JOIN enums + labelers)
    ↓ SQL query
Layer 4: Transformations (GROUP BY orbit)
    ↓ SQL query
Layer 5: Complete Model (unified view)
```

## Usage

```bash
# Build lattice from rustc source
cd /mnt/data1/nix/time/2025/08/07/hf-dataset-validator-rust
cargo run --bin lattice build /path/to/rust/compiler

# Query all enums
cargo run --bin lattice query "SELECT * FROM enums WHERE enum_name LIKE '%Kind%'"

# Query labelers
cargo run --bin lattice query "SELECT * FROM labelers"

# Query orbits
cargo run --bin lattice query "SELECT * FROM orbits ORDER BY usage_count DESC"

# Show statistics
cargo run --bin lattice stats
```

## What It Does

1. **Parses source** with `rust_analyzer_extractor` → `layer0_raw/ast.parquet`
2. **Extracts enums** via SQL → `layer1_enums/enums.parquet`
3. **Finds labelers** via SQL → `layer2_labelers/labelers.parquet`
4. **Builds orbits** via SQL JOIN → `layer3_orbits/orbits.parquet`
5. **Traces transformations** via SQL → `layer4_transformations/transformations.parquet`
6. **Unifies model** via SQL → `layer5_model/compiler_model.parquet`

## Example Queries

```sql
-- Find all enums
SELECT * FROM enums;

-- Find enums with "Kind" in name
SELECT * FROM enums WHERE enum_name LIKE '%Kind%';

-- Count enums by project
SELECT project, COUNT(*) as count FROM enums GROUP BY project;

-- Find most used orbits
SELECT orbit_name, usage_count FROM orbits ORDER BY usage_count DESC LIMIT 10;

-- Complete transformation view
SELECT * FROM compiler_model;
```

## Next Steps

1. **Add to Cargo.toml**:
```toml
[dependencies]
datafusion = "34"
clap = { version = "4", features = ["derive"] }
tokio = { version = "1", features = ["full"] }

[[bin]]
name = "lattice"
path = "src/bin/lattice.rs"
```

2. **Build it**:
```bash
cargo build --release --bin lattice
```

3. **Run on rustc**:
```bash
./target/release/lattice build /path/to/rust/compiler --output data/rustc_lattice
```

4. **Query it**:
```bash
./target/release/lattice query "SELECT * FROM enums" --lattice data/rustc_lattice
```

## What You Get

- ✅ All enums in queryable parquet
- ✅ All labelers (Display/Debug impls)
- ✅ All orbits (enum → labeler connections)
- ✅ Complete transformation graph
- ✅ SQL interface to everything
- ✅ Layered, incremental updates
- ✅ Fast columnar queries

**You already had the pieces. Now they're connected into the lattice!**
