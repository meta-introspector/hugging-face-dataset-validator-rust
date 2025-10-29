use anyhow::Result;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::models::{ProcessingPhase, RustAnalyzerRecord};
use crate::extractor_traits::PhaseExtractor;
use crate::utils::{next_processing_order, detect_element_type, extract_element_name, create_mock_symbol_data};

pub struct NameResolutionExtractor {
    rust_version: String,
    analyzer_version: String,
}

impl NameResolutionExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { rust_version, analyzer_version }
    }
}

impl PhaseExtractor for NameResolutionExtractor {
    fn extract_data(&mut self, source_code: &str, file_path: &Path, processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        let mut records = Vec::new();

        for (line_num, line) in source_code.lines().enumerate() {
            if line.contains("fn ") || line.contains("struct ") || line.contains("enum ") {
                let record = RustAnalyzerRecord {
                    id: format!("{}:{}:name_resolution", file_path.display(), line_num + 1),
                    file_path: file_path.to_string_lossy().to_string(),
                    line: (line_num + 1) as u32,
                    column: 1,
                    phase: ProcessingPhase::NameResolution.as_str().to_string(),
                    processing_order: next_processing_order(processing_order),
                    element_type: detect_element_type(line),
                    element_name: extract_element_name(line),
                    element_signature: Some(line.trim().to_string()),
                    syntax_data: None,
                    symbol_data: Some(create_mock_symbol_data(line)),
                    type_data: None,
                    diagnostic_data: None,
                    processing_time_ms: 2,
                    timestamp: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
                    rust_version: self.rust_version.clone(),
                    analyzer_version: self.analyzer_version.clone(),
                    source_snippet: line.to_string(),
                    context_before: None,
                    context_after: None,
                };

                records.push(record);
            }
        }

        Ok(records)
    }
}
