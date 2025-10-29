use anyhow::Result;
use std::path::Path;
use crate::models::{RustAnalyzerRecord};
use crate::extractor_traits::PhaseExtractor;

pub struct CompletionsExtractor {
    _rust_version: String,
    _analyzer_version: String,
}

impl CompletionsExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { _rust_version: rust_version, _analyzer_version: analyzer_version }
    }
}

impl PhaseExtractor for CompletionsExtractor {
    fn extract_data(&mut self, _source_code: &str, _file_path: &Path, _processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        Ok(Vec::new()) // TODO: Implement completions extraction
    }
}

pub struct HoverExtractor {
    _rust_version: String,
    _analyzer_version: String,
}

impl HoverExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { _rust_version: rust_version, _analyzer_version: analyzer_version }
    }
}

impl PhaseExtractor for HoverExtractor {
    fn extract_data(&mut self, _source_code: &str, _file_path: &Path, _processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        Ok(Vec::new()) // TODO: Implement hover extraction
    }
}

pub struct GotoDefinitionExtractor {
    _rust_version: String,
    _analyzer_version: String,
}

impl GotoDefinitionExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { _rust_version: rust_version, _analyzer_version: analyzer_version }
    }
}

impl PhaseExtractor for GotoDefinitionExtractor {
    fn extract_data(&mut self, _source_code: &str, _file_path: &Path, _processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        Ok(Vec::new()) // TODO: Implement goto definition extraction
    }
}

pub struct FindReferencesExtractor {
    _rust_version: String,
    _analyzer_version: String,
}

impl FindReferencesExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { _rust_version: rust_version, _analyzer_version: analyzer_version }
    }
}

impl PhaseExtractor for FindReferencesExtractor {
    fn extract_data(&mut self, _source_code: &str, _file_path: &Path, _processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        Ok(Vec::new()) // TODO: Implement find references extraction
    }
}
