use anyhow::Result;
use std::path::Path;
use std::sync::Arc;
use arrow::array::{StringArray, UInt32Array, UInt64Array};
use arrow::record_batch::RecordBatch;
use parquet::arrow::ArrowWriter;
use parquet::file::properties::WriterProperties;
use crate::models::{ProcessingPhase, RustAnalyzerRecord};

/// Write phase records to Parquet files, splitting if they exceed size limits
/// 
/// This method handles the conversion from our internal record format to
/// Parquet files suitable for Git LFS and HuggingFace datasets. It automatically
/// splits large datasets into multiple files to stay under the 10MB Git LFS
/// recommended limit.
/// 
/// # Size Management Strategy
/// 
/// 1. Write a small sample to estimate bytes per record
/// 2. Calculate maximum records per file based on 9MB limit (90% of 10MB for safety)
/// 3. Split into multiple files if necessary
/// 4. Use consistent naming: data.parquet or data-00000-of-00003.parquet
/// 
/// # Compression
/// 
/// Uses Snappy compression for optimal balance of compression ratio and
/// decompression speed, which is ideal for ML workloads.
pub fn write_phase_to_parquet(records: &[RustAnalyzerRecord], phase: &ProcessingPhase, output_dir: &Path) -> Result<()> {
    const MAX_FILE_SIZE_MB: usize = 9; // Stay under 10MB for Git LFS

    let phase_dir = output_dir.join(format!("{}-phase", phase.as_str()));
    std::fs::create_dir_all(&phase_dir)?;

    if records.is_empty() {
        println!("No records for phase {:?}, skipping", phase);
        return Ok(());
    }

    // Estimate size per record by writing a small sample
    // This helps us determine how many records can fit in each file
    let sample_size = std::cmp::min(100, records.len());
    let sample_records = &records[0..sample_size];
    
    let temp_file = phase_dir.join("temp_sample.parquet");
    write_records_to_parquet(sample_records, &temp_file)?;
    
    let sample_size_bytes = std::fs::metadata(&temp_file)?.len();
    std::fs::remove_file(&temp_file)?;
    
    // Calculate maximum records per file with 10% safety margin
    let bytes_per_record = sample_size_bytes as f64 / sample_size as f64;
    let max_records_per_file = ((MAX_FILE_SIZE_MB * 1024 * 1024) as f64 * 0.9 / bytes_per_record) as usize;
    
    println!("Estimated {} bytes per record, max {} records per file", bytes_per_record as usize, max_records_per_file);

    if records.len() <= max_records_per_file {
        // Single file case - all records fit in one file
        let output_file = phase_dir.join("data.parquet");
        write_records_to_parquet(records, &output_file)?;
        
        let file_size_mb = std::fs::metadata(&output_file)?.len() as f64 / (1024.0 * 1024.0);
        println!("Created single file: {} ({:.2} MB)", output_file.display(), file_size_mb);
    } else {
        // Multiple files case - split into chunks
        let num_files = (records.len() + max_records_per_file - 1) / max_records_per_file;
        
        for (file_idx, chunk) in records.chunks(max_records_per_file).enumerate() {
            let output_file = phase_dir.join(format!("data-{:05}-of-{:05}.parquet", file_idx, num_files));
            write_records_to_parquet(chunk, &output_file)?;
            
            let file_size_mb = std::fs::metadata(&output_file)?.len() as f64 / (1024.0 * 1024.0);
            println!("Created chunk {}/{}: {} ({:.2} MB, {} records)", 
                file_idx + 1, num_files, output_file.display(), file_size_mb, chunk.len());
        }
    }

    Ok(())
}

/// Write records to a single Parquet file using Apache Arrow
/// 
/// This method handles the low-level conversion from our Rust data structures
/// to Apache Arrow format and then to Parquet. It defines the schema and
/// handles all the type conversions necessary for efficient storage.
/// 
/// # Schema Design
/// 
/// The schema is designed to be:
/// - **Strongly typed**: Proper types for numeric and string data
/// - **Nullable where appropriate**: Optional fields can be null
/// - **ML-friendly**: Easy to load into pandas, polars, or other ML frameworks
/// - **Queryable**: Supports efficient filtering and aggregation
/// 
/// # Compression Strategy
/// 
/// Uses Snappy compression which provides:
/// - Fast compression/decompression (important for ML workloads)
/// - Good compression ratio for text-heavy data
/// - Wide compatibility across Arrow/Parquet ecosystems
pub fn write_records_to_parquet(records: &[RustAnalyzerRecord], output_file: &Path) -> Result<()> {
    use arrow::datatypes::{DataType, Field, Schema};

    // Define the Arrow schema for our dataset
    // This schema is designed to be compatible with HuggingFace datasets
    // and efficient for machine learning workloads
    let schema = Arc::new(Schema::new(vec![
        // === Identification Fields ===
        Field::new("id", DataType::Utf8, false),                    // Unique record ID
        Field::new("file_path", DataType::Utf8, false),             // Source file path
        Field::new("line", DataType::UInt32, false),                // Line number (1-based)
        Field::new("column", DataType::UInt32, false),              // Column number (1-based)
        
        // === Phase Information ===
        Field::new("phase", DataType::Utf8, false),                 // Processing phase name
        Field::new("processing_order", DataType::UInt32, false),    // Processing sequence
        
        // === Element Information ===
        Field::new("element_type", DataType::Utf8, false),          // Type of code element
        Field::new("element_name", DataType::Utf8, true),           // Element name (nullable)
        Field::new("element_signature", DataType::Utf8, true),      // Full signature (nullable)
        
        // === Semantic Analysis Data (JSON) ===
        Field::new("syntax_data", DataType::Utf8, true),            // Parsing results (JSON)
        Field::new("symbol_data", DataType::Utf8, true),            // Symbol resolution (JSON)
        Field::new("type_data", DataType::Utf8, true),              // Type inference (JSON)
        Field::new("diagnostic_data", DataType::Utf8, true),        // Diagnostics (JSON)
        
        // === Processing Metadata ===
        Field::new("processing_time_ms", DataType::UInt64, false),  // Processing time
        Field::new("timestamp", DataType::UInt64, false),           // Unix timestamp
        Field::new("rust_version", DataType::Utf8, false),          // Rust version
        Field::new("analyzer_version", DataType::Utf8, false),      // Analyzer version
        
        // === Source Code Context ===
        Field::new("source_snippet", DataType::Utf8, false),        // Source code line
        Field::new("context_before", DataType::Utf8, true),         // Previous line (nullable)
        Field::new("context_after", DataType::Utf8, true),          // Next line (nullable)
    ]));

    // Convert Rust data structures to Arrow arrays
    // This is where we transform our semantic analysis data into
    // the columnar format that Parquet expects
    
    // Extract all field values into separate vectors for Arrow conversion
    let ids: Vec<String> = records.iter().map(|r| r.id.clone()).collect();
    let file_paths: Vec<String> = records.iter().map(|r| r.file_path.clone()).collect();
    let lines: Vec<u32> = records.iter().map(|r| r.line).collect();
    let columns: Vec<u32> = records.iter().map(|r| r.column).collect();
    let phases: Vec<String> = records.iter().map(|r| r.phase.clone()).collect();
    let processing_orders: Vec<u32> = records.iter().map(|r| r.processing_order).collect();
    let element_types: Vec<String> = records.iter().map(|r| r.element_type.clone()).collect();
    let element_names: Vec<Option<String>> = records.iter().map(|r| r.element_name.clone()).collect();
    let element_signatures: Vec<Option<String>> = records.iter().map(|r| r.element_signature.clone()).collect();
    let syntax_data: Vec<Option<String>> = records.iter().map(|r| r.syntax_data.clone()).collect();
    let symbol_data: Vec<Option<String>> = records.iter().map(|r| r.symbol_data.clone()).collect();
    let type_data: Vec<Option<String>> = records.iter().map(|r| r.type_data.clone()).collect();
    let diagnostic_data: Vec<Option<String>> = records.iter().map(|r| r.diagnostic_data.clone()).collect();
    let processing_times: Vec<u64> = records.iter().map(|r| r.processing_time_ms).collect();
    let timestamps: Vec<u64> = records.iter().map(|r| r.timestamp).collect();
    let rust_versions: Vec<String> = records.iter().map(|r| r.rust_version.clone()).collect();
    let analyzer_versions: Vec<String> = records.iter().map(|r| r.analyzer_version.clone()).collect();
    let source_snippets: Vec<String> = records.iter().map(|r| r.source_snippet.clone()).collect();
            let context_before: Vec<Option<String>> = records.iter().map(|r| r.context_before.clone()).collect();    let context_afters: Vec<Option<String>> = records.iter().map(|r| r.context_after.clone()).collect();

    // Create Arrow arrays from the extracted data
    // Arrow arrays are the columnar data structures that Parquet uses internally
    let id_array = Arc::new(StringArray::from(ids));
    let file_path_array = Arc::new(StringArray::from(file_paths));
    let line_array = Arc::new(UInt32Array::from(lines));
    let column_array = Arc::new(UInt32Array::from(columns));
    let phase_array = Arc::new(StringArray::from(phases));
    let processing_order_array = Arc::new(UInt32Array::from(processing_orders));
    let element_type_array = Arc::new(StringArray::from(element_types));
    let element_name_array = Arc::new(StringArray::from(element_names));
    let element_signature_array = Arc::new(StringArray::from(element_signatures));
    let syntax_data_array = Arc::new(StringArray::from(syntax_data));
    let symbol_data_array = Arc::new(StringArray::from(symbol_data));
    let type_data_array = Arc::new(StringArray::from(type_data));
    let diagnostic_data_array = Arc::new(StringArray::from(diagnostic_data));
    let processing_time_array = Arc::new(UInt64Array::from(processing_times));
    let timestamp_array = Arc::new(UInt64Array::from(timestamps));
    let rust_version_array = Arc::new(StringArray::from(rust_versions));
    let analyzer_version_array = Arc::new(StringArray::from(analyzer_versions));
    let source_snippet_array = Arc::new(StringArray::from(source_snippets));
            let context_before_array = Arc::new(StringArray::from(context_before));    let context_after_array = Arc::new(StringArray::from(context_afters));

    // Create a record batch (a chunk of columnar data)
    // This represents all our records in Arrow's columnar format
    let batch = RecordBatch::try_new(
        schema.clone(),
        vec![
            id_array,
            file_path_array,
            line_array,
            column_array,
            phase_array,
            processing_order_array,
            element_type_array,
            element_name_array,
            element_signature_array,
            syntax_data_array,
            symbol_data_array,
            type_data_array,
            diagnostic_data_array,
            processing_time_array,
            timestamp_array,
            rust_version_array,
            analyzer_version_array,
            source_snippet_array,
            context_before_array,
            context_after_array,
        ],
    )?;

    // Write the record batch to a Parquet file
    // Configure compression and other properties for optimal ML usage
    let file = std::fs::File::create(output_file)?;
    let props = WriterProperties::builder()
        .set_compression(parquet::basic::Compression::SNAPPY)  // Fast compression/decompression
        .build();
    
    let mut writer = ArrowWriter::try_new(file, schema, Some(props))?;
    writer.write(&batch)?;
    writer.close()?;

    Ok(())
}
