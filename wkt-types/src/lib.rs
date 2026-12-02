//! `prost-wkt` adds helper methods to deal with protobuf well known types.
//!
//! The crate is `no_std` with `alloc` when its default `std` feature is off.
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod pbtime;
pub use crate::pbtime::*;

mod pbstruct;
pub use crate::pbstruct::*;

mod pbany;
pub use crate::pbany::*;

mod pbempty;
pub use crate::pbempty::*;

mod pbmask;
pub use crate::pbmask::*;

pub use prost_wkt::MessageSerde;
