//! This library provides data types for working with standard
//! identifiers—such as ISBNs, ISSNs, or ORCID iDs—that are frequently
//! used in the context of bibliographic metadata or authority records.

mod issn;

pub use issn::{Issn, ParseIssnError};
