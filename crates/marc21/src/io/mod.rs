//! Utilities to read and write MARC-Records.

mod compression;
mod reader;

pub use compression::{Compression, Decoder, Encoder};
pub use reader::{
    ByteRecordsIter, MarcReadOptions, MarcReader, ReadMarcError,
};
