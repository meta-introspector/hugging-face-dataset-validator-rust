# Import Plan: zos-server + zombie-driver2

## Goal

Import and analyze two major projects with complete data:
1. **Source code** → AST parquet (syn parsing)
2. **ELF binaries** → Instruction parquet (goblin + capstone)
3. **Perf data** → Performance parquet (existing perf captures)

## Projects to Import

### 1. zos-server
- Location: TBD (need to locate)
- Type: Server application
- Data: Source + binaries + perf

### 2. zombie-driver2
- Location: `~/zombie_driver2/` (207 .rs files)
- Type: Binary analysis tools
- Data: Source + binaries + perf

## Import Pipeline

```
Project
  ├─ Source (.rs files)
  │   ↓ lattice build
  │   → layer0_raw/ast.parquet
  │   → layer1_enums/enums.parquet
  │   → layer2_labelers/labelers.parquet
  │
  ├─ Binaries (.so, executables)
  │   ↓ goblin + capstone
  │   → layer0_raw/instructions.parquet
  │   → layer0_raw/symbols.parquet
  │
  └─ Perf data (.data files)
      ↓ perf script
      → layer0_raw/perf.parquet
      → layer0_raw/syscalls.parquet
```

## Implementation Steps

### Step 1: Locate Projects

```bash
# Find zos-server
locate zos-server | grep -E "\.(rs|toml)$" | head -5

# Verify zombie-driver2
ls ~/zombie_driver2/*.rs | wc -l
```

### Step 2: Build Source Lattice

```bash
# zombie-driver2
cd /mnt/data1/nix/time/2025/08/07/hf-dataset-validator-rust
./target/debug/lattice build ~/zombie_driver2 --output data/zombie_driver2_lattice

# zos-server (once located)
./target/debug/lattice build /path/to/zos-server --output data/zos_server_lattice
```

### Step 3: Extract Binary Data

Create new tool: `extract_binaries.rs`

```rust
// Extract from compiled binaries
fn extract_binary_data(binary_path: &Path, output: &Path) -> Result<()> {
    // 1. Symbols with goblin
    let symbols = extract_symbols(binary_path)?;
    write_parquet(output.join("symbols.parquet"), &symbols)?;
    
    // 2. Instructions with capstone
    let instructions = disassemble_all(binary_path)?;
    write_parquet(output.join("instructions.parquet"), &instructions)?;
    
    // 3. Strings
    let strings = extract_strings(binary_path)?;
    write_parquet(output.join("strings.parquet"), &strings)?;
    
    Ok(())
}
```

### Step 4: Import Perf Data

Use existing perf data from `data/71_flakes_perf/`:

```bash
# Convert perf data to parquet
for perf_file in data/71_flakes_perf/*.data; do
    perf script -i $perf_file > ${perf_file}.txt
    parse_perf_to_parquet ${perf_file}.txt > ${perf_file}.parquet
done
```

### Step 5: Unify in Lattice

```bash
# Query across all data
./target/debug/lattice query "
    SELECT 
        ast.element_name,
        instructions.mnemonic,
        perf.sample_count
    FROM ast
    JOIN instructions ON ast.element_name = instructions.function_name
    JOIN perf ON instructions.function_name = perf.symbol
    WHERE ast.element_type = 'enum'
" --lattice data/zombie_driver2_lattice
```

## Expected Output

```
data/
├── zombie_driver2_lattice/
│   ├── layer0_raw/
│   │   ├── ast.parquet/          # 207 .rs files parsed
│   │   ├── instructions.parquet/ # All instructions from binaries
│   │   ├── symbols.parquet/      # All symbols
│   │   ├── strings.parquet/      # All strings
│   │   └── perf.parquet/         # Performance data
│   ├── layer1_enums/
│   ├── layer2_labelers/
│   ├── layer3_orbits/
│   ├── layer4_transformations/
│   └── layer5_model/
│
└── zos_server_lattice/
    └── (same structure)
```

## Queries to Run

### 1. Find all enums
```sql
SELECT element_name, COUNT(*) as usage
FROM ast
WHERE element_type = 'enum'
GROUP BY element_name
ORDER BY usage DESC
```

### 2. Most executed instructions
```sql
SELECT mnemonic, COUNT(*) as count
FROM instructions
GROUP BY mnemonic
ORDER BY count DESC
LIMIT 10
```

### 3. Hot functions (perf + instructions)
```sql
SELECT 
    perf.symbol,
    COUNT(DISTINCT instructions.address) as instruction_count,
    SUM(perf.sample_count) as total_samples
FROM perf
JOIN instructions ON perf.symbol = instructions.function_name
GROUP BY perf.symbol
ORDER BY total_samples DESC
LIMIT 20
```

### 4. Enum → Instruction correlation
```sql
SELECT 
    ast.element_name as enum_name,
    instructions.mnemonic,
    COUNT(*) as usage_count
FROM ast
JOIN instructions ON ast.file_path = instructions.source_file
WHERE ast.element_type = 'enum'
GROUP BY ast.element_name, instructions.mnemonic
ORDER BY usage_count DESC
```

## Tools to Build

1. **`extract_binaries.rs`** - Goblin + Capstone extraction
2. **`import_perf.rs`** - Perf data → parquet
3. **`unified_query.rs`** - Cross-layer queries

## Timeline

- **Day 1**: Locate projects, build source lattices
- **Day 2**: Extract binary data
- **Day 3**: Import perf data
- **Day 4**: Unified queries and analysis
- **Day 5**: Documentation and visualization

## Success Metrics

- [ ] zombie-driver2: 207 .rs files → parquet
- [ ] zos-server: All source → parquet
- [ ] All binaries → instructions parquet
- [ ] All perf data → parquet
- [ ] Cross-layer queries working
- [ ] Complete lattice for both projects

## Next Command

```bash
# Start with zombie-driver2
./target/debug/lattice build ~/zombie_driver2 --output data/zombie_driver2_lattice
```
