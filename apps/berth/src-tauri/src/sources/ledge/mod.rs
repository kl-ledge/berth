//! The Ledge widget's source: the sessions of the Ledge daemon, waiting ones first.

// The model is unused outside tests until the source (the next task) wires it in, which removes this.
#![cfg_attr(not(test), allow(dead_code))]

pub mod model;
