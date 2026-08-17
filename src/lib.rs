#![no_std]

pub mod r#trait;
pub mod types;

pub use r#trait::FemEngine;
pub use types::{FemContext, FemIdentity, FemInput, FemOutput, FemStatus};

pub const FEM_BASE_ID: &str = "rr-fem-base-v0.1";
