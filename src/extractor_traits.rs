use anyhow::Result;
use std::path::Path;
use crate::models::RustAnalyzerRecord;

pub trait PhaseExtractor {
    fn extract_data(&mut self, source_code: &str, file_path: &Path, processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>>;
}
