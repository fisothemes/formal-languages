# Formal Languages

A Rust crate for exploring and modeling concepts from formal language theory.

This library provides foundational traits and types for representing **formal languages**, **alphabets**, **grammars**, and **automata** in a generic and composable way.  
It aims to serve as a reusable core for building tools that work with regular, context-free, and context-sensitive languages.

> [!WARNING]  
> **Work in progress!**
> This crate is in early development and its API is experimental.

## Objectives

- Provide minimal and extensible **core traits** for formal language theory.
- Allow users to define their own alphabets, languages, and grammars.
- Favour **composition over restriction** using minimal trait bounds and cloning assumptions.

## Concept

The crate defines the following building blocks:

- **Language:** A set of strings over an alphabet.
- **Alphabet:** A finite set of symbols.
- **Symbol:** Represents terminals and non-terminals.
- **Production:** General trait for grammar production rules (CFG/CSG support planned).

These abstractions are designed to be generic and interoperable, enabling extensions such as deterministic finite automata (DFA), context-free grammars (CFG), and beyond.