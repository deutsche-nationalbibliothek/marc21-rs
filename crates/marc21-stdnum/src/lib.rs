//! This library provides data types for working with standard
//! identifiers—such as ISBNs, ISSNs, or ORCID iDs—that are frequently
//! used in the context of bibliographic metadata or authority records.

mod isni;
mod issn;
mod orcid;

pub use isni::{Isni, ParseIsniError};
pub use issn::{Issn, ParseIssnError};
pub use orcid::{Orcid, ParseOrcidError};
