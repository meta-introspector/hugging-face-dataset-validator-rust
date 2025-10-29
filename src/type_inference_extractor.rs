use anyhow::Result;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::models::{ProcessingPhase, RustAnalyzerRecord};
use crate::extractor_traits::PhaseExtractor;
use crate::utils::{next_processing_order, extract_variable_name, create_mock_type_data};

pub struct TypeInferenceExtractor {
    rust_version: String,
    analyzer_version: String,
}

impl TypeInferenceExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { rust_version, analyzer_version }
    }
}

impl PhaseExtractor for TypeInferenceExtractor {
    fn extract_data(&mut self, source_code: &str, file_path: &Path, processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        let mut records = Vec::new();

        for (line_num, line) in source_code.lines().enumerate() {
            if line.contains("let ") || line.contains("-> ") {
                let record = RustAnalyzerRecord {
                    id: format!("{}:{}:type_inference", file_path.display(), line_num + 1),
                    file_path: file_path.to_string_lossy().to_string(),
                    line: (line_num + 1) as u32,
                    column: 1,
                    phase: ProcessingPhase::TypeInference.as_str().to_string(),
                    processing_order: next_processing_order(processing_order),
                    element_type: "variable_or_return".to_string(),
                    element_name: extract_variable_name(line),
                    element_signature: None,
                    syntax_data: None,
                    symbol_data: None,
                    type_data: Some(create_mock_type_data(line)),
                    diagnostic_data: None,
                    processing_time_ms: 3,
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
