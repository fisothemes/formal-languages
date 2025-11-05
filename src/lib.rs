//! A comprehensive library for formal language theory and automata
//!
//! This crate provides implementations of the Chomsky hierarchy:
//! - Type 3: Regular languages (DFA, NFA, Regular Expressions)
//! - Type 2: Context-free languages (CFG, PDA)
//! - Type 1: Context-sensitive languages (CSG, LBA)
//! - Type 0: Recursively enumerable languages (Unrestricted grammars, Turing machines)

pub mod traits;

pub mod regular;
pub mod context_free;
pub mod context_sensitive;
pub mod recursively_enum;
pub mod shared;

pub use traits::{
    Alphabet, ContextFreeProduction, Derivation, Grammar, Language, Production, Symbol,
    DFA, NFA, FiniteAutomaton,
};

pub mod prelude {
    pub use crate::traits::*;
}