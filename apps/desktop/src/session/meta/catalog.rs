//! Row lookup and family costs for a large session catalog.

pub use claw_runtime::catalog::*;

pub(crate) static CATALOG: claw_kernel::Slot<Catalog> = claw_kernel::Slot::new();
