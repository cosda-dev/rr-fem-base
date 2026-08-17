use crate::types::{FemIdentity, FemInput, FemOutput};

pub trait FemEngine {
    fn identity(&self) -> FemIdentity<'_>;
    fn execute<'a>(&self, input: FemInput<'a>) -> FemOutput<'a>;
}
