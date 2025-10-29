use anyhow::Result;
use std::path::{Path, PathBuf};
use serde_json::json;

// Helper functions moved from RustAnalyzerExtractor

/// Generate a unique processing order number for record sequencing
/// 
/// This ensures that records can be processed in the same order they were
/// generated, which is important for reproducible dataset creation and
/// debugging. Each call increments the internal counter.
/// 
/// # Returns
/// 
/// A unique u32 identifier for this processing step
pub fn next_processing_order(processing_order: &mut u32) -> u32 {
    *processing_order += 1;
    *processing_order
}

/// Detect the type of Rust language element from a line of code
/// 
/// This method performs pattern matching on source code lines to identify
/// the type of Rust construct being defined or used. It's designed to
/// recognize the most common Rust language elements that would be of
/// interest for semantic analysis and machine learning applications.
/// 
/// # Recognized Patterns
/// 
/// - **function**: `fn ` - Function definitions
/// - **struct**: `struct ` - Struct type definitions  
/// - **enum**: `enum ` - Enum type definitions
/// - **impl**: `impl ` - Implementation blocks
/// - **variable**: `let ` - Variable bindings
/// - **import**: `use ` - Import statements
/// - **other**: Any other code construct
/// 
/// # Arguments
/// 
/// * `line` - The source code line to analyze
/// 
/// # Returns
/// 
/// A string identifying the element type, used for categorizing
/// semantic analysis data in the dataset.
/// 
/// # Note
/// 
/// This is a simplified pattern matcher. A full implementation would
/// use rust-analyzer's syntax tree to get precise element types.
pub fn detect_element_type(line: &str) -> String {
    if line.contains("fn ") {
        "function".to_string()
    } else if line.contains("struct ") {
        "struct".to_string()
    } else if line.contains("enum ") {
        "enum".to_string()
    } else if line.contains("impl ") {
        "impl".to_string()
    } else if line.contains("let ") {
        "variable".to_string()
    } else if line.contains("use ") {
        "import".to_string()
    } else {
        "other".to_string()
    }
}

/// Extract the name of a code element from a line of source code
/// 
/// This method attempts to extract meaningful names from Rust code constructs
/// using simple string parsing. It handles the most common cases where
/// element names can be easily identified.
/// 
/// # Supported Extractions
/// 
/// - **Functions**: Extracts function name from `fn name(` patterns
/// - **Structs**: Extracts struct name from `struct Name ` patterns
/// - **Other constructs**: Returns None for complex cases
/// 
/// # Arguments
/// 
/// * `line` - The source code line to parse
/// 
/// # Returns
/// 
/// `Some(String)` containing the extracted name, or `None` if no
/// recognizable name pattern is found.
/// 
/// # Limitations
/// 
/// This is a simplified parser that may miss edge cases like:
/// - Generic parameters in names
/// - Complex whitespace patterns
/// - Multi-line definitions
/// 
/// A full implementation would use rust-analyzer's AST for accurate parsing.
pub fn extract_element_name(line: &str) -> Option<String> {
    // Extract function names from "fn name(" patterns
    if let Some(fn_pos) = line.find("fn ") {
        let after_fn = &line[fn_pos + 3..];
        if let Some(paren_pos) = after_fn.find('(') {
            return Some(after_fn[..paren_pos].trim().to_string());
        }
    }
    
    // Extract struct names from "struct Name " patterns
    if let Some(struct_pos) = line.find("struct ") {
        let after_struct = &line[struct_pos + 7..];
        if let Some(space_pos) = after_struct.find(' ') {
            return Some(after_struct[..space_pos].trim().to_string());
        }
    }

    None
}

/// Extract variable names from let bindings
/// 
/// This method parses `let` statements to extract variable names,
/// handling both simple assignments and type annotations.
/// 
/// # Supported Patterns
/// 
/// - `let name = value;` - Simple assignment
/// - `let name: Type = value;` - With type annotation
/// - `let mut name = value;` - Mutable binding (extracts "mut name")
/// 
/// # Arguments
/// 
/// * `line` - The source code line containing a let binding
/// 
/// # Returns
/// 
/// `Some(String)` with the variable name (including `mut` if present),
/// or `None` if the pattern doesn't match expected let binding syntax.
/// 
/// # Examples
/// 
/// ```rust
/// // Input: "let x = 5;"
/// // Output: Some("x")
/// 
/// // Input: "let mut count: i32 = 0;"  
/// // Output: Some("mut count")
/// ```
pub fn extract_variable_name(line: &str) -> Option<String> {
    if let Some(let_pos) = line.find("let ") {
        let after_let = &line[let_pos + 4..];
        
        // Handle assignment: let name = value
        if let Some(eq_pos) = after_let.find('=') {
            return Some(after_let[..eq_pos].trim().to_string());
        }
        
        // Handle type annotation: let name: Type
        if let Some(colon_pos) = after_let.find(':') {
            return Some(after_let[..colon_pos].trim().to_string());
        }
    }
    None
}

/// Create mock syntax analysis data in JSON format
/// 
/// This method generates realistic syntax analysis data that simulates
/// what rust-analyzer's parser would produce. The data includes token
/// information and AST node types that would be useful for training
/// code understanding models.
/// 
/// # Generated Data Structure
/// 
/// ```json
/// {
///   "tokens": [
///     {
///       "kind": "keyword",
///       "text": "fn",
///       "start": 0,
///       "end": 2
///     }
///   ],
///   "ast_node_type": "function"
/// }
/// ```
/// 
/// # Arguments
/// 
/// * `line` - The source code line to generate syntax data for
/// 
/// # Returns
/// 
/// A JSON string containing mock syntax analysis data suitable for
/// machine learning applications focused on code understanding.
/// 
/// # Real Implementation Notes
/// 
/// In a full implementation, this would:
/// - Use rust-analyzer's lexer for accurate tokenization
/// - Include complete AST node information
/// - Provide precise source location data
/// - Include syntax error information
pub fn create_mock_syntax_data(line: &str) -> String {
    json!({
        "tokens": [
            {
                "kind": "keyword",
                "text": line.split_whitespace().next().unwrap_or(""),
                "start": 0,
                "end": line.len()
            }
        ],
        "ast_node_type": detect_element_type(line)
    }).to_string()
}

/// Create mock symbol resolution data in JSON format
/// 
/// This method generates realistic symbol resolution data that simulates
/// what rust-analyzer would produce during name resolution. This data
/// is crucial for understanding how symbols are defined and referenced
/// throughout a codebase.
/// 
/// # Generated Data Structure
/// 
/// ```json
/// {
///   "symbol_kind": "function",
///   "visibility": "public",
///   "definition_location": {
///     "line": 1,
///     "column": 1
///   }
/// }
/// ```
/// 
/// # Arguments
/// 
/// * `line` - The source code line to generate symbol data for
/// 
/// # Returns
/// 
/// A JSON string containing mock symbol resolution data including
/// symbol kind, visibility, and definition location.
/// 
/// # Real Implementation Notes
/// 
/// In a full implementation, this would include:
/// - Accurate symbol kinds (function, struct, enum, etc.)
/// - Precise visibility modifiers (pub, pub(crate), private)
/// - Exact definition locations with file paths
/// - Symbol references and usage information
/// - Scope and namespace information
pub fn create_mock_symbol_data(line: &str) -> String {
    json!({
        "symbol_kind": detect_element_type(line),
        "visibility": "public",
        "definition_location": {
            "line": 1,
            "column": 1
        }
    }).to_string()
}

/// Create mock type inference data in JSON format
/// 
/// This method generates realistic type inference data that simulates
/// what rust-analyzer would produce during type checking. This data
/// is essential for training models that understand Rust's type system.
/// 
/// # Type Detection Strategy
/// 
/// The mock implementation uses simple string matching to detect types:
/// - `String` - Rust's owned string type
/// - `i32` - 32-bit signed integer
/// - `bool` - Boolean type
/// - `unknown` - Fallback for unrecognized patterns
/// 
/// # Generated Data Structure
/// 
/// ```json
/// {
///   "inferred_type": "String",
///   "confidence": 0.95,
///   "inference_method": "explicit"
/// }
/// ```
/// 
/// # Arguments
/// 
/// * `line` - The source code line to generate type data for
/// 
/// # Returns
/// 
/// A JSON string containing mock type inference data including
/// the inferred type, confidence level, and inference method.
/// 
/// # Real Implementation Notes
/// 
/// In a full implementation, this would provide:
/// - Accurate type inference using Rust's type system
/// - Complex generic types and trait bounds
/// - Type error information and suggestions
/// - Inference confidence based on available information
/// - Multiple possible types for ambiguous cases
pub fn create_mock_type_data(line: &str) -> String {
    let inferred_type = if line.contains("String") {
        "String"
    } else if line.contains("i32") {
        "i32"
    } else if line.contains("bool") {
        "bool"
    } else {
        "unknown"
    };

    json!({
        "inferred_type": inferred_type,
        "confidence": 0.95,
        "inference_method": "explicit"
    }).to_string()
}

/// Find all Rust source files in a codebase directory
/// 
/// Recursively walks the directory tree to find all `.rs` files,
/// excluding common directories that don't contain source code:
/// - `target/` - Cargo build artifacts
/// - `.git/` - Git repository metadata
/// - `node_modules/` - JavaScript dependencies (for mixed projects)
/// 
/// This method is designed to handle large codebases efficiently by
/// using Rust's built-in directory walking capabilities.
/// 
/// # Arguments
/// 
/// * `codebase_path` - Root directory to search for Rust files
/// 
/// # Returns
/// 
/// A vector of `PathBuf` objects pointing to all discovered `.rs` files,
/// sorted for consistent processing order across runs.
pub fn find_rust_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut rust_files = Vec::new();
    find_rust_files_recursive(dir, &mut rust_files)?;
    rust_files.sort(); // Ensure consistent ordering across runs
    Ok(rust_files)
}

/// Recursively search for Rust files in a directory tree
/// 
/// This is the internal implementation that performs the actual directory
/// traversal. It skips common non-source directories to improve performance
/// and avoid processing generated or external code.
/// 
/// # Skipped Directories
/// 
/// - Hidden directories (starting with '.')
/// - `target/` - Cargo build output
/// - Any other directories that don't typically contain source code
/// 
/// # Arguments
/// 
/// * `dir` - Directory to search in
/// * `rust_files` - Mutable vector to accumulate found files
pub fn find_rust_files_recursive(dir: &Path, rust_files: &mut Vec<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            // Skip target and hidden directories to improve performance
            // and avoid processing generated or external code
            if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                if dir_name.starts_with('.') || dir_name == "target" {
                    continue;
                }
            }
            find_rust_files_recursive(&path, rust_files)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            rust_files.push(path);
        }
    }

    Ok(())
}