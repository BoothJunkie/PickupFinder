//! VORendersSearch core library
//!
//! Provides shared functionality for indexing and searching audio transcripts.

pub mod db;
pub mod hash;
pub mod normalize;
pub mod probe;
pub mod search;
pub mod transcribe;
pub mod types;

pub use types::{FileRecord, QueryResult, SegmentRecord};
