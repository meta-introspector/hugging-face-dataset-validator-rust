use anyhow::Result;
use std::path::Path;
use crate::models::{RustAnalyzerRecord};
use crate::extractor_traits::PhaseExtractor;

pub struct DiagnosticsExtractor {
    _rust_version: String,
    _analyzer_version: String,
}

impl DiagnosticsExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { _rust_version: rust_version, _analyzer_version: analyzer_version }
    }
}

impl PhaseExtractor for DiagnosticsExtractor {
    fn extract_data(&mut self, _source_code: &str, _file_path: &Path, _processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        Ok(Vec::new()) // TODO: Implement diagnostics extraction
    }
}
