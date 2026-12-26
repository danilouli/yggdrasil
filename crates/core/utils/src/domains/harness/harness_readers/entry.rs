use ygg_domain::graph::Harness;
use ygg_domain::harness::{HarnessReader, HarnessReaderError};

/// Canonical registry of [`HarnessReader`] ports: at most one reader per [`Harness`].
#[derive(Default)]
pub struct HarnessReaders {
    readers: Vec<Box<dyn HarnessReader>>,
}

impl HarnessReaders {
    /// Registers `reader`; refuses a second reader for the same [`Harness`].
    ///
    /// # Errors
    ///
    /// [`HarnessReaderError::DuplicateReader`] when a reader for its harness is registered.
    pub fn register(
        &mut self,
        reader: impl HarnessReader + 'static,
    ) -> Result<(), HarnessReaderError> {
        let pending: Box<dyn HarnessReader> = Box::new(reader);
        todo!("pending impl: {:?}", (self.readers.len(), pending.harness()))
    }

    /// Every registered reader, in registration order.
    pub fn all(&self) -> &[Box<dyn HarnessReader>] {
        todo!("pending impl: {}", self.readers.len())
    }

    /// Looks up the reader for `harness`.
    ///
    /// # Errors
    ///
    /// [`HarnessReaderError::NoReader`] when no reader is registered for `harness`.
    pub fn get(&self, harness: Harness) -> Result<&dyn HarnessReader, HarnessReaderError> {
        todo!("pending impl: {:?}", (self.readers.len(), harness))
    }
}
