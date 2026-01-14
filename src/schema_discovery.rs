//! # Schema Discovery Tool
//! 
//! Discover and inspect parquet schemas before building queries

use anyhow::Result;
use datafusion::prelude::*;
use std::path::Path;

pub struct SchemaDiscovery {
    ctx: SessionContext,
}

impl SchemaDiscovery {
    pub fn new() -> Self {
        Self {
            ctx: SessionContext::new(),
        }
    }
    
    /// List all parquet files in a directory
    pub fn list_tables(&self, dir: &Path) -> Result<Vec<String>> {
        let mut tables = Vec::new();
        
        if !dir.exists() {
            return Ok(tables);
        }
        
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_dir() {
                // Recursively check subdirectories
                let sub_tables = self.list_tables(&path)?;
                tables.extend(sub_tables);
            } else if path.extension().and_then(|s| s.to_str()) == Some("parquet") {
                tables.push(path.display().to_string());
            }
        }
        
        Ok(tables)
    }
    
    /// Show schema of a parquet file
    pub async fn show_schema(&mut self, parquet_path: &str) -> Result<()> {
        // Register the table
        let table_name = "temp_table";
        self.ctx.register_parquet(
            table_name,
            parquet_path,
            ParquetReadOptions::default(),
        ).await?;
        
        // Query to get schema
        let df = self.ctx.sql(&format!("SELECT * FROM {} LIMIT 1", table_name)).await?;
        let batches = df.collect().await?;
        
        if let Some(batch) = batches.first() {
            println!("\n📋 Schema for: {}", parquet_path);
            println!("   Columns: {}", batch.num_columns());
            println!("   Fields:");
            
            for field in batch.schema().fields() {
                println!("     - {} : {:?}", field.name(), field.data_type());
            }
        }
        
        Ok(())
    }
    
    /// Select sample rows from a table
    pub async fn select_sample(&mut self, parquet_path: &str, limit: usize) -> Result<()> {
        use datafusion::arrow::util::pretty;
        
        let table_name = "temp_table";
        self.ctx.register_parquet(
            table_name,
            parquet_path,
            ParquetReadOptions::default(),
        ).await?;
        
        let df = self.ctx.sql(&format!("SELECT * FROM {} LIMIT {}", table_name, limit)).await?;
        let batches = df.collect().await?;
        
        println!("\n📊 Sample data from: {}", parquet_path);
        pretty::print_batches(&batches)?;
        
        Ok(())
    }
    
    /// List all databases (directories with parquet files)
    pub fn list_databases(&self, root: &Path) -> Result<Vec<String>> {
        let mut databases = Vec::new();
        
        if !root.exists() {
            return Ok(databases);
        }
        
        for entry in std::fs::read_dir(root)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_dir() {
                // Check if this directory contains parquet files
                let has_parquet = std::fs::read_dir(&path)?
                    .filter_map(|e| e.ok())
                    .any(|e| {
                        e.path().extension().and_then(|s| s.to_str()) == Some("parquet")
                    });
                
                if has_parquet {
                    databases.push(path.display().to_string());
                }
                
                // Also check subdirectories
                let sub_dbs = self.list_databases(&path)?;
                databases.extend(sub_dbs);
            }
        }
        
        Ok(databases)
    }
    
    /// Count rows in a table
    pub async fn count_rows(&mut self, parquet_path: &str) -> Result<usize> {
        let table_name = "temp_table";
        self.ctx.register_parquet(
            table_name,
            parquet_path,
            ParquetReadOptions::default(),
        ).await?;
        
        let df = self.ctx.sql(&format!("SELECT COUNT(*) as count FROM {}", table_name)).await?;
        let batches = df.collect().await?;
        
        if let Some(batch) = batches.first() {
            if let Some(array) = batch.column(0).as_any().downcast_ref::<datafusion::arrow::array::Int64Array>() {
                return Ok(array.value(0) as usize);
            }
        }
        
        Ok(0)
    }
}
