use std::ops::Range;

use wasmparser::BinaryReaderError;

/// Error for parsing
#[derive(Debug)]
#[allow(clippy::enum_variant_names)]
pub enum Error {
    IO(std::io::Error),
    UnknownId(String),
    InvalidOperation(String),
    InstrumentationError(String),
    BinaryReaderError(BinaryReaderError),
    Multiple(Vec<Self>),
    UnknownVersion(u32),
    UnknownSection {
        section_id: u8,
    },
    UnhandledPayload(String),
    MissingFunctionEnd {
        func_range: Range<u64>,
    },
    IncorrectDataCount {
        declared_count: usize,
        actual_count: usize,
    },
    ConversionError(String),
    IncorrectCodeCounts {
        function_section_count: usize,
        code_section_declared_count: usize,
        code_section_actual_count: usize,
    },
    MultipleStartSections,
    TruncatedSection {
        range: Range<u64>,
    },
    InvalidMemoryReservedByte {
        func_range: Range<u64>,
    },
    ComponentNestingTooDeep {
        depth: u32,
    },
}

impl From<BinaryReaderError> for Error {
    fn from(e: BinaryReaderError) -> Self {
        Self::BinaryReaderError(e)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::IO(err) => {
                write!(f, "IO error: {err}")
            }
            Error::UnknownId(err) => {
                write!(f, "Unknown id: {err}")
            }
            Error::InvalidOperation(err) => {
                write!(f, "Invalid operation: {err}")
            }
            Error::InstrumentationError(err) => {
                write!(f, "Instrumentation error: {err}")
            }
            Error::BinaryReaderError(err) => {
                write!(f, "Error from wasmparser: {}", err)
            }
            Error::Multiple(errs) => {
                write!(f, "Multiple errors:")?;
                for err in errs {
                    write!(f, "\n\t{err}")?;
                }
                writeln!(f)
            }
            Error::UnknownVersion(ver) => {
                write!(f, "Unknown version: {}", ver)
            }
            Error::UnknownSection { section_id } => {
                write!(f, "Unknown section: {}", section_id)
            }
            Error::UnhandledPayload(debug) => {
                write!(f, "Unhandled payload variant: {}", debug)
            }
            Error::MissingFunctionEnd { func_range } => {
                write!(
                    f,
                    "Missing function End for function in range {} - {}",
                    func_range.start, func_range.end
                )
            }
            Error::IncorrectDataCount {
                declared_count,
                actual_count,
            } => {
                write!(
                    f,
                    "Incorrect data count. Declared: {}, actual: {}",
                    declared_count, actual_count
                )
            }
            Error::ConversionError(s) => {
                write!(
                    f,
                    "Unable to convert wasmparser type to wasm-encoder: {}",
                    s
                )
            }
            Error::IncorrectCodeCounts {
                function_section_count,
                code_section_declared_count,
                code_section_actual_count,
            } => {
                write!(
                    f,
                    "Incorrect code counts. Function section count: {}, code section declared count: {}, code section actual count: {}",
                    function_section_count, code_section_declared_count, code_section_actual_count
                )
            }
            Error::MultipleStartSections => {
                write!(f, "Multiple start sections")
            }
            Error::TruncatedSection { range } => {
                write!(
                    f,
                    "Nested section declares byte range {}-{} that exceeds the available input",
                    range.start, range.end
                )
            }
            Error::InvalidMemoryReservedByte { func_range } => {
                write!(f, "Found a `memory.*` instruction with an invalid reserved byte in function at {:?}", func_range)
            }
            Error::ComponentNestingTooDeep { depth } => {
                write!(
                    f,
                    "Component nesting depth {} exceeds the maximum supported depth",
                    depth
                )
            }
        }
    }
}

impl std::error::Error for Error {}
