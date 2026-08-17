#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FemStatus {
    Seed,
    Active,
    Suspended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FemIdentity<'a> {
    pub slug: &'a str,
    pub fac: &'a str,
    pub fap: &'a str,
    pub rrp: &'a str,
    pub partner: &'a str,
    pub domain: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FemContext<'a> {
    pub astc: &'a str,
    pub hi_owner: &'a str,
    pub rna: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FemInput<'a> {
    pub payload: &'a [u8],
    pub context: FemContext<'a>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FemOutput<'a> {
    pub accepted: bool,
    pub artifact_ref: &'a str,
    pub status: FemStatus,
}
