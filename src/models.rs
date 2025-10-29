use serde::{Deserialize, Serialize};


/// Represents different phases of rust-analyzer processing
/// 
/// Each phase corresponds to a major step in semantic analysis that rust-analyzer
/// performs when understanding Rust code. The phases are ordered roughly by
/// their execution sequence in a real compiler/language server.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProcessingPhase {
    /// Syntax tree generation and tokenization
    /// - Converts source text into structured syntax trees
    /// - Handles parse errors and recovery
    /// - Tokenizes source code into meaningful units
    Parsing,
    
    /// Symbol binding and scope analysis
    /// - Resolves names to their definitions
    /// - Analyzes import statements and module structure
    /// - Builds symbol tables and scope hierarchies
    NameResolution,
    
    /// Type checking and inference
    /// - Infers types for variables and expressions
    /// - Checks type compatibility and constraints
    /// - Resolves generic parameters and trait bounds
    TypeInference,
    
    /// High-level intermediate representation generation
    /// - Converts AST to HIR for semantic analysis
    /// - Performs desugaring and normalization
    /// - Builds semantic model of the code
    HirGeneration,
    
    /// Error and warning generation
    /// - Produces compiler diagnostics
    /// - Suggests fixes and improvements
    /// - Validates code correctness
    Diagnostics,
    
    /// Code completion suggestions
    /// - Generates completion candidates
    /// - Ranks suggestions by relevance
    /// - Provides context-aware completions
    Completions,
    
    /// Hover information display
    /// - Shows type information on hover
    /// - Displays documentation and signatures
    /// - Provides quick help for symbols
    Hover,
    
    /// Go-to-definition navigation
    /// - Finds definition locations for symbols
    /// - Handles cross-file navigation
    /// - Resolves complex symbol references
    GotoDefinition,
    
    /// Find all references to symbols
    /// - Locates all usages of a symbol
    /// - Handles renaming operations
    /// - Provides reference highlighting
    FindReferences,
}

impl ProcessingPhase {
    /// Convert phase to string representation for file naming
    pub fn as_str(&self) -> &'static str {
        match self {
            ProcessingPhase::Parsing => "parsing",
            ProcessingPhase::NameResolution => "name_resolution",
            ProcessingPhase::TypeInference => "type_inference", 
            ProcessingPhase::HirGeneration => "hir_generation",
            ProcessingPhase::Diagnostics => "diagnostics",
            ProcessingPhase::Completions => "completions",
            ProcessingPhase::Hover => "hover",
            ProcessingPhase::GotoDefinition => "goto_definition",
            ProcessingPhase::FindReferences => "find_references",
        }
    }
}

/// Main data structure representing a single semantic analysis record
/// 
/// Each record captures one semantic analysis event during rust-analyzer processing.
/// This could be parsing a single line, resolving a symbol, inferring a type, etc.
/// The record includes both the analysis results and metadata about the process.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustAnalyzerRecord {
    // === Identification Fields ===
    /// Unique identifier for this analysis record
    /// Format: "file_path:line:phase" for easy tracking
    pub id: String,
    
    /// Path to the source file being analyzed
    pub file_path: String,
    
    /// Line number in the source file (1-based)
    pub line: u32,
    
    /// Column number in the source file (1-based)
    pub column: u32,
    
    // === Phase Information ===
    /// Which processing phase generated this record
    pub phase: String,
    
    /// Order of processing within the analysis session
    /// Useful for understanding the sequence of operations
    pub processing_order: u32,
    
    // === Element Information ===
    /// Type of code element being analyzed
    /// Examples: "function", "struct", "variable", "import", "expression"
    pub element_type: String,
    
    /// Name of the element (if applicable)
    /// For functions: function name, for variables: variable name, etc.
    pub element_name: Option<String>,
    
    /// Full signature or declaration of the element
    /// For functions: full signature, for types: full definition
    pub element_signature: Option<String>,
    
    // === Semantic Analysis Data (JSON-serialized) ===
    /// Syntax tree and parsing information
    /// Contains AST nodes, token information, parse errors
    pub syntax_data: Option<String>,
    
    /// Symbol resolution and scope information
    /// Contains symbol tables, scope hierarchies, import resolution
    pub symbol_data: Option<String>,
    
    /// Type inference and checking information
    /// Contains inferred types, type errors, constraint solving
    pub type_data: Option<String>,
    
    /// Diagnostic information (errors, warnings, suggestions)
    /// Contains error messages, severity levels, suggested fixes
    pub diagnostic_data: Option<String>,
    
    // === Processing Metadata ===
    /// Time taken to perform this analysis step (in milliseconds)
    pub processing_time_ms: u64,
    
    /// Unix timestamp when this analysis was performed
    pub timestamp: u64,
    
    /// Version of Rust compiler/toolchain used
    pub rust_version: String,
    
    /// Version of rust-analyzer used for analysis
    pub analyzer_version: String,
    
    // === Source Code Context ===
    /// The actual source code snippet being analyzed
    pub source_snippet: String,
    
    /// Source code from the line before (for context)
    pub context_before: Option<String>,
    
    /// Source code from the line after (for context)
    pub context_after: Option<String>,
}

// Phase-specific data structures for detailed semantic information
// These are serialized to JSON and stored in the main record

/// Data captured during the parsing phase
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsingPhaseData {
    pub file_path: String,
    pub source_code: String,
    pub syntax_tree_json: String, // Serialized syntax tree
    pub tokens: Vec<TokenInfo>,
    pub parse_errors: Vec<ParseErrorInfo>,
    pub parse_time_ms: u64,
}

/// Information about individual tokens
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenInfo {
    pub kind: String,      // Token type (keyword, identifier, literal, etc.)
    pub text: String,      // Actual token text
    pub start: u32,        // Start position in source
    pub end: u32,          // End position in source
    pub line: u32,         // Line number
    pub column: u32,       // Column number
}

/// Information about parse errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseErrorInfo {
    pub message: String,   // Error message
    pub start: u32,        // Error start position
    pub end: u32,          // Error end position
    pub severity: String,  // Error severity level
}

/// Data captured during the name resolution phase
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NameResolutionPhaseData {
    pub file_path: String,
    pub symbols: Vec<SymbolInfo>,
    pub scopes: Vec<ScopeInfo>,
    pub imports: Vec<ImportInfo>,
    pub unresolved_names: Vec<UnresolvedNameInfo>,
    pub resolution_time_ms: u64,
}

/// Information about resolved symbols
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolInfo {
    pub name: String,                    // Symbol name
    pub kind: String,                    // Symbol kind (function, struct, variable, etc.)
    pub definition_location: LocationInfo, // Where the symbol is defined
    pub visibility: String,              // Public, private, etc.
    pub signature: Option<String>,       // Full signature if applicable
}

/// Information about lexical scopes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScopeInfo {
    pub scope_id: String,           // Unique scope identifier
    pub parent_scope: Option<String>, // Parent scope (for nested scopes)
    pub start: u32,                 // Scope start position
    pub end: u32,                   // Scope end position
    pub symbols: Vec<String>,       // Symbols defined in this scope
}

/// Information about import statements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportInfo {
    pub path: String,               // Import path
    pub alias: Option<String>,      // Import alias (if any)
    pub location: LocationInfo,     // Location of import statement
    pub resolved: bool,             // Whether import was successfully resolved
}

/// Information about unresolved names
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnresolvedNameInfo {
    pub name: String,               // Unresolved name
    pub location: LocationInfo,     // Where the name appears
    pub context: String,            // Context where resolution failed
}

/// Generic location information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationInfo {
    pub file_path: String,
    pub line: u32,
    pub column: u32,
    pub start: u32,
    pub end: u32,
}

/// Data captured during the type inference phase
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeInferencePhaseData {
    pub file_path: String,
    pub type_assignments: Vec<TypeAssignmentInfo>,
    pub type_errors: Vec<TypeErrorInfo>,
    pub inferred_types: Vec<InferredTypeInfo>,
    pub inference_time_ms: u64,
}

/// Information about type assignments
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeAssignmentInfo {
    pub location: LocationInfo,     // Where the type is assigned
    pub expression: String,         // Expression being typed
    pub inferred_type: String,      // The inferred type
    pub confidence: f32,            // Confidence in the inference (0.0-1.0)
}

/// Information about type errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeErrorInfo {
    pub message: String,                // Error message
    pub location: LocationInfo,         // Error location
    pub expected_type: Option<String>,  // Expected type (if known)
    pub actual_type: Option<String>,    // Actual type (if known)
}

/// Information about inferred types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferredTypeInfo {
    pub symbol_name: String,        // Name of symbol being typed
    pub location: LocationInfo,     // Location of symbol
    pub inferred_type: String,      // The inferred type
    pub inference_method: String,   // How the type was inferred
}
