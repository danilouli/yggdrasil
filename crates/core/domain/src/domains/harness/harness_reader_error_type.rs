use crate::domains::graph::Harness;

/// Why registering, routing or reading through a [`HarnessReader`](super::HarnessReader) failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HarnessReaderError {
    /// A reader was already registered for this harness.
    DuplicateReader(Harness),
    /// No reader is registered for this harness.
    NoReader(Harness),
    /// The requested session was not found in the harness.
    NotFound { harness: Harness, native_id: String },
    /// The file uses an unsupported transcript version or invalid header (e.g. dsh v0–v3).
    UnsupportedFormat { harness: Harness, detail: String },
    /// Filesystem or mid-file decode failure while reading the harness.
    Io { harness: Harness, detail: String },
}
