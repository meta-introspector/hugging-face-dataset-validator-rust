//! # Lattice CLI - Query the Parquet Lattice
//!
//! Command-line interface for building and querying the parquet lattice.
//!
//! ## Usage
//!
//! ```bash
//! # Build lattice from source
//! cargo run --bin lattice build /path/to/rust/project
//!
//! # Query any layer
//! cargo run --bin lattice query "SELECT * FROM enums WHERE enum_name LIKE '%Kind%'"
//!
//! # Show statistics
//! cargo run --bin lattice stats
//! ```

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use hf_dataset_validator::lattice_builder::LatticeBuilder;
use hf_dataset_validator::schema_discovery::SchemaDiscovery;

#[derive(Parser)]
#[command(name = "lattice")]
#[command(about = "Build and query the Parquet Lattice", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build lattice from source directory
    Build {
        /// Source directory to analyze
        source_dir: PathBuf,
        
        /// Output directory for parquet files
        #[arg(short, long, default_value = "data/lattice")]
        output: PathBuf,
    },
    
    /// Query the lattice with SQL
    Query {
        /// SQL query to execute
        sql: String,
        
        /// Lattice directory
        #[arg(short, long, default_value = "data/lattice")]
        lattice: PathBuf,
    },
    
    /// Show lattice statistics
    Stats {
        /// Lattice directory
        #[arg(short, long, default_value = "data/lattice")]
        lattice: PathBuf,
    },
    
    /// List all tables (parquet files)
    ListTables {
        /// Directory to scan
        #[arg(default_value = "data/lattice")]
        dir: PathBuf,
    },
    
    /// List all databases (directories with parquet)
    ListDatabases {
        /// Root directory to scan
        #[arg(default_value = "data/lattice")]
        root: PathBuf,
    },
    
    /// Show schema of a parquet file
    ShowSchema {
        /// Path to parquet file
        parquet_file: PathBuf,
    },
    
    /// Select sample rows from a table
    Select {
        /// Path to parquet file
        parquet_file: PathBuf,
        
        /// Number of rows to show
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Build { source_dir, output } => {
            build_lattice(&source_dir, &output).await?;
        }
        
        Commands::Query { sql, lattice } => {
            query_lattice(&sql, &lattice).await?;
        }
        
        Commands::Stats { lattice } => {
            show_stats(&lattice).await?;
        }
        
        Commands::ListTables { dir } => {
            list_tables(&dir).await?;
        }
        
        Commands::ListDatabases { root } => {
            list_databases(&root).await?;
        }
        
        Commands::ShowSchema { parquet_file } => {
            show_schema(&parquet_file).await?;
        }
        
        Commands::Select { parquet_file, limit } => {
            select_sample(&parquet_file, limit).await?;
        }
    }
    
    Ok(())
}

async fn build_lattice(source_dir: &PathBuf, output: &PathBuf) -> Result<()> {
    println!("🔨 Building Parquet Lattice");
    println!("   Source: {}", source_dir.display());
    println!("   Output: {}\n", output.display());
    
    let mut builder = LatticeBuilder::new(output)?;
    builder.build_from_source(source_dir).await?;
    
    println!("\n✅ Lattice built successfully!");
    println!("   Query with: cargo run --bin lattice query \"SELECT * FROM enums\"");
    
    Ok(())
}

async fn query_lattice(sql: &str, lattice_dir: &PathBuf) -> Result<()> {
    use datafusion::prelude::*;
    use datafusion::arrow::util::pretty;
    
    println!("🔍 Querying lattice...\n");
    
    let ctx = SessionContext::new();
    
    // Register all layers
    for layer in &["layer0_raw", "layer1_enums", "layer2_labelers", "layer3_orbits", "layer4_transformations", "layer5_model"] {
        let layer_dir = lattice_dir.join(layer);
        if layer_dir.exists() {
            for entry in std::fs::read_dir(&layer_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("parquet") {
                    let table_name = path.file_stem().unwrap().to_str().unwrap();
                    ctx.register_parquet(
                        table_name,
                        path.to_str().unwrap(),
                        ParquetReadOptions::default(),
                    ).await?;
                }
            }
        }
    }
    
    // Execute query
    let df = ctx.sql(sql).await?;
    let batches = df.collect().await?;
    
    // Print results
    pretty::print_batches(&batches)?;
    
    println!("\n✅ Query complete ({} rows)", batches.iter().map(|b| b.num_rows()).sum::<usize>());
    
    Ok(())
}

async fn show_stats(lattice_dir: &PathBuf) -> Result<()> {
    use datafusion::prelude::*;
    
    println!("📊 Lattice Statistics\n");
    
    let ctx = SessionContext::new();
    
    // Register all tables
    for layer in &["layer0_raw", "layer1_enums", "layer2_labelers", "layer3_orbits", "layer4_transformations", "layer5_model"] {
        let layer_dir = lattice_dir.join(layer);
        if layer_dir.exists() {
            println!("Layer: {}", layer);
            for entry in std::fs::read_dir(&layer_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("parquet") {
                    let table_name = path.file_stem().unwrap().to_str().unwrap();
                    ctx.register_parquet(
                        table_name,
                        path.to_str().unwrap(),
                        ParquetReadOptions::default(),
                    ).await?;
                    
                    // Count rows
                    let df = ctx.sql(&format!("SELECT COUNT(*) as count FROM {}", table_name)).await?;
                    let batches = df.collect().await?;
                    if let Some(batch) = batches.first() {
                        if let Some(array) = batch.column(0).as_any().downcast_ref::<datafusion::arrow::array::Int64Array>() {
                            println!("  {} {} rows", table_name, array.value(0));
                        }
                    }
                }
            }
            println!();
        }
    }
    
    Ok(())
}

async fn list_tables(dir: &PathBuf) -> Result<()> {
    println!("📋 Listing tables in: {}\n", dir.display());
    
    let discovery = SchemaDiscovery::new();
    let tables = discovery.list_tables(dir)?;
    
    for (i, table) in tables.iter().enumerate() {
        println!("  {}. {}", i + 1, table);
    }
    
    println!("\n✅ Found {} tables", tables.len());
    Ok(())
}

async fn list_databases(root: &PathBuf) -> Result<()> {
    println!("🗄️  Listing databases in: {}\n", root.display());
    
    let discovery = SchemaDiscovery::new();
    let databases = discovery.list_databases(root)?;
    
    for (i, db) in databases.iter().enumerate() {
        println!("  {}. {}", i + 1, db);
    }
    
    println!("\n✅ Found {} databases", databases.len());
    Ok(())
}

async fn show_schema(parquet_file: &PathBuf) -> Result<()> {
    let mut discovery = SchemaDiscovery::new();
    discovery.show_schema(parquet_file.to_str().unwrap()).await?;
    Ok(())
}

async fn select_sample(parquet_file: &PathBuf, limit: usize) -> Result<()> {
    let mut discovery = SchemaDiscovery::new();
    discovery.select_sample(parquet_file.to_str().unwrap(), limit).await?;
    Ok(())
}
