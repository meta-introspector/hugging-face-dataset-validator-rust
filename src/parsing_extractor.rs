use anyhow::Result;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::models::{ProcessingPhase, RustAnalyzerRecord};
use crate::extractor_traits::PhaseExtractor;
use crate::utils::{next_processing_order, detect_element_type, extract_element_name, create_mock_syntax_data};

pub struct ParsingExtractor {
    rust_version: String,
    analyzer_version: String,
}

impl ParsingExtractor {
    pub fn new(rust_version: String, analyzer_version: String) -> Self {
        Self { rust_version, analyzer_version }
    }
}

impl PhaseExtractor for ParsingExtractor {
    fn extract_data(&mut self, source_code: &str, file_path: &Path, processing_order: &mut u32) -> Result<Vec<RustAnalyzerRecord>> {
        let mut records = Vec::new();
        let lines: Vec<&str> = source_code.lines().collect();

        for (line_num, line) in lines.iter().enumerate() {
            if line.trim().is_empty() {
                continue;
            }

            let record = RustAnalyzerRecord {
                id: format!("{}:{}:parsing", file_path.display(), line_num + 1),
                file_path: file_path.to_string_lossy().to_string(),
                line: (line_num + 1) as u32,
                column: 1,
                phase: ProcessingPhase::Parsing.as_str().to_string(),
                processing_order: next_processing_order(processing_order),
                element_type: detect_element_type(line),
                element_name: extract_element_name(line),
                element_signature: None,
                syntax_data: Some(create_mock_syntax_data(line)),
                symbol_data: None,
                type_data: None,
                diagnostic_data: None,
                processing_time_ms: 1,
                timestamp: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
                rust_version: self.rust_version.clone(),
                analyzer_version: self.analyzer_version.clone(),
                source_snippet: line.to_string(),
                context_before: if line_num > 0 { Some(lines[line_num - 1].to_string()) } else { None },
                context_after: if line_num + 1 < lines.len() { Some(lines[line_num + 1].to_string()) } else { None },
            };

            records.push(record);
        }

        Ok(records)
    }
}
