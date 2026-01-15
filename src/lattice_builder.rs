//! # Parquet Lattice Builder
//! 
//! Connects rust_analyzer_extractor, llvm_ir_extractor, and parquet_validator
//! into a layered query system for complete compiler analysis.
//!
//! ## Architecture
//!
//! ```
//! Layer 0: Raw Data (syn AST, LLVM IR, strings)
//!     ↓ query
//! Layer 1: Enums (extracted from AST)
//!     ↓ query
//! Layer 2: Labelers (Display/Debug impls)
//!     ↓ query
//! Layer 3: Orbits (processing stages)
//!     ↓ query
//! Layer 4: Transformations (input → output)
//!     ↓ query
//! Layer 5: Complete Model
//! ```

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use datafusion::prelude::*;
use datafusion::arrow::array::*;
use datafusion::arrow::datatypes::*;
use datafusion::arrow::record_batch::RecordBatch;

use crate::rust_analyzer_extractor::{RustAnalyzerExtractor, ProcessingPhase};
use crate::llvm_ir_extractor::LLVMIRExtractor;
use crate::parquet_validator::ParquetValidator;

pub struct LatticeBuilder {
    output_dir: PathBuf,
    ctx: SessionContext,
}

impl LatticeBuilder {
    pub fn new(output_dir: impl AsRef<Path>) -> Result<Self> {
        let output_dir = output_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&output_dir)?;
        
        Ok(Self {
            output_dir,
            ctx: SessionContext::new(),
        })
    }
    
    /// Build complete lattice from source directory
    pub async fn build_from_source(&mut self, source_dir: impl AsRef<Path>) -> Result<()> {
        println!("🔨 Building Parquet Lattice...\n");
        
        // Layer 0: Extract raw data
        self.build_layer0(source_dir.as_ref()).await?;
        
        // Layer 1: Extract enums
        self.build_layer1().await?;
        
        // Layer 2: Extract labelers
        self.build_layer2().await?;
        
        // Layer 3: Build orbits
        self.build_layer3().await?;
        
        // Layer 4: Trace transformations
        self.build_layer4().await?;
        
        // Layer 5: Unify model
        self.build_layer5().await?;
        
        println!("✅ Lattice complete!");
        Ok(())
    }
    
    /// Layer 0: Extract raw data using existing extractors
    async fn build_layer0(&mut self, source_dir: &Path) -> Result<()> {
        println!("📊 Layer 0: Extracting raw data...");
        
        let layer0_dir = self.output_dir.join("layer0_raw");
        std::fs::create_dir_all(&layer0_dir)?;
        
        // Use rust_analyzer_extractor for AST
        let mut analyzer = RustAnalyzerExtractor::new()?;
        let phases = vec![
            ProcessingPhase::Parsing,
            ProcessingPhase::NameResolution,
            ProcessingPhase::TypeInference,
        ];
        
        analyzer.process_codebase_to_parquet(
            source_dir,
            &phases,
            &layer0_dir.join("ast.parquet"),
        )?;
        
        println!("  ✓ AST data extracted");
        
        // Register parsing phase table
        let parsing_path = layer0_dir.join("ast.parquet/parsing-phase/data.parquet");
        if parsing_path.exists() {
            self.ctx.register_parquet(
                "ast",
                parsing_path.to_str().unwrap(),
                ParquetReadOptions::default(),
            ).await?;
            println!("  ✓ Registered 'ast' table from parsing phase");
        }
        
        Ok(())
    }
    
    /// Layer 1: Extract enums from AST
    async fn build_layer1(&mut self) -> Result<()> {
        println!("📊 Layer 1: Extracting enums...");
        
        let layer1_dir = self.output_dir.join("layer1_enums");
        std::fs::create_dir_all(&layer1_dir)?;
        
        // Query: Find all enum definitions
        let enums = self.ctx.sql("
            SELECT 
                file_path as project,
                element_name as enum_name,
                element_signature as variants,
                line,
                source_snippet
            FROM ast
            WHERE element_type = 'Enum'
            ORDER BY file_path, line
        ").await?;
        
        // Write to parquet
        let batches = enums.collect().await?;
        self.write_parquet(&layer1_dir.join("enums.parquet"), &batches)?;
        
        // Register for next layer
        self.ctx.register_parquet(
            "enums",
            layer1_dir.join("enums.parquet").to_str().unwrap(),
            ParquetReadOptions::default(),
        ).await?;
        
        println!("  ✓ {} enums extracted", batches.iter().map(|b| b.num_rows()).sum::<usize>());
        Ok(())
    }
    
    /// Layer 2: Extract labelers (Display/Debug impls)
    async fn build_layer2(&mut self) -> Result<()> {
        println!("📊 Layer 2: Extracting labelers...");
        
        let layer2_dir = self.output_dir.join("layer2_labelers");
        std::fs::create_dir_all(&layer2_dir)?;
        
        // Query: Find Display/Debug implementations
        let labelers = self.ctx.sql("
            SELECT 
                file_path as project,
                element_name as enum_name,
                'Display' as labeler_type,
                source_snippet
            FROM ast
            WHERE element_type = 'Impl' 
              AND (element_signature LIKE '%Display%' 
                OR element_signature LIKE '%Debug%')
        ").await?;
        
        let batches = labelers.collect().await?;
        self.write_parquet(&layer2_dir.join("labelers.parquet"), &batches)?;
        
        self.ctx.register_parquet(
            "labelers",
            layer2_dir.join("labelers.parquet").to_str().unwrap(),
            ParquetReadOptions::default(),
        ).await?;
        
        println!("  ✓ {} labelers extracted", batches.iter().map(|b| b.num_rows()).sum::<usize>());
        Ok(())
    }
    
    /// Layer 3: Build orbits (processing stages)
    async fn build_layer3(&mut self) -> Result<()> {
        println!("📊 Layer 3: Building orbits...");
        
        let layer3_dir = self.output_dir.join("layer3_orbits");
        std::fs::create_dir_all(&layer3_dir)?;
        
        // Query: Connect enums with their labelers
        let orbits = self.ctx.sql("
            SELECT 
                e.enum_name as orbit_name,
                e.project,
                l.labeler_type,
                COUNT(*) as usage_count
            FROM enums e
            LEFT JOIN labelers l ON e.enum_name = l.enum_name
            GROUP BY e.enum_name, e.project, l.labeler_type
        ").await?;
        
        let batches = orbits.collect().await?;
        self.write_parquet(&layer3_dir.join("orbits.parquet"), &batches)?;
        
        self.ctx.register_parquet(
            "orbits",
            layer3_dir.join("orbits.parquet").to_str().unwrap(),
            ParquetReadOptions::default(),
        ).await?;
        
        println!("  ✓ {} orbits built", batches.iter().map(|b| b.num_rows()).sum::<usize>());
        Ok(())
    }
    
    /// Layer 4: Trace transformations
    async fn build_layer4(&mut self) -> Result<()> {
        println!("📊 Layer 4: Tracing transformations...");
        
        let layer4_dir = self.output_dir.join("layer4_transformations");
        std::fs::create_dir_all(&layer4_dir)?;
        
        // Query: Build transformation graph
        let transformations = self.ctx.sql("
            SELECT 
                o.orbit_name,
                o.project,
                o.labeler_type,
                o.usage_count,
                'source' as input_type,
                'output' as output_type
            FROM orbits o
            ORDER BY o.usage_count DESC
        ").await?;
        
        let batches = transformations.collect().await?;
        self.write_parquet(&layer4_dir.join("transformations.parquet"), &batches)?;
        
        println!("  ✓ {} transformations traced", batches.iter().map(|b| b.num_rows()).sum::<usize>());
        Ok(())
    }
    
    /// Layer 5: Unify complete model
    async fn build_layer5(&mut self) -> Result<()> {
        println!("📊 Layer 5: Building complete model...");
        
        let layer5_dir = self.output_dir.join("layer5_model");
        std::fs::create_dir_all(&layer5_dir)?;
        
        // Register transformations
        self.ctx.register_parquet(
            "transformations",
            self.output_dir.join("layer4_transformations/transformations.parquet").to_str().unwrap(),
            ParquetReadOptions::default(),
        ).await?;
        
        // Query: Unify all layers
        let model = self.ctx.sql("
            SELECT 
                t.project,
                t.orbit_name,
                t.labeler_type,
                t.usage_count,
                t.input_type,
                t.output_type
            FROM transformations t
            ORDER BY t.usage_count DESC
        ").await?;
        
        let batches = model.collect().await?;
        self.write_parquet(&layer5_dir.join("compiler_model.parquet"), &batches)?;
        
        println!("  ✓ Complete model unified");
        Ok(())
    }
    
    /// Helper: Write record batches to parquet
    fn write_parquet(&self, path: &Path, batches: &[RecordBatch]) -> Result<()> {
        use parquet::arrow::ArrowWriter;
        use parquet::file::properties::WriterProperties;
        use std::fs::File;
        
        if batches.is_empty() {
            return Ok(());
        }
        
        // Create parent directory
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        
        let file = File::create(path)?;
        let props = WriterProperties::builder().build();
        let mut writer = ArrowWriter::try_new(file, batches[0].schema(), Some(props))?;
        
        for batch in batches {
            writer.write(batch)?;
        }
        
        writer.close()?;
        Ok(())
    }
    
    /// Query any layer
    pub async fn query(&mut self, sql: &str) -> Result<Vec<RecordBatch>> {
        let df = self.ctx.sql(sql).await?;
        Ok(df.collect().await?)
    }
}
