
/// A formal language - a set of strings over an alphabet
pub trait Language {
    type Symbol;
    fn recognizes(&self, input: &[Self::Symbol]) -> bool;
}

/// A symbol in a grammar (terminal or non-terminal)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Symbol<N, T> {
    NonTerminal(N),
    Terminal(T),
}

/// An alphabet - a finite set of symbols
pub trait Alphabet {
    type Symbol;

    fn symbols(&self) -> &[Self::Symbol];
    fn contains(&self, symbol: &Self::Symbol) -> bool;
}

/// General production rule
pub trait Production {
    type NonTerminal;
    type Terminal;

    fn lhs(&self) -> &[Symbol<Self::NonTerminal, Self::Terminal>];
    fn rhs(&self) -> &[Symbol<Self::NonTerminal, Self::Terminal>];
}

/// Helper trait for context-free productions
pub trait ContextFreeProduction: Production {
    /// Get the single non-terminal on the LHS
    /// Returns None if this is not a valid CF production
    fn head(&self) -> Option<&Self::NonTerminal> {
        let lhs = self.lhs();
        if lhs.len() == 1 {
            if let Symbol::NonTerminal(nt) = &lhs[0] {
                return Some(nt);
            }
        }
        None
    }
}

// Blanket implementation
impl<T: Production> ContextFreeProduction for T {}

///
pub trait Grammar {
    type NonTerminal;
    type Terminal;
    type Production: Production<
        NonTerminal = Self::NonTerminal,
        Terminal = Self::Terminal,
    >;

    /// The start symbol
    fn start_symbol(&self) -> &Self::NonTerminal;

    /// All production rules
    fn productions(&self) -> &[Self::Production];

    /// Check if this is a context-free grammar
    fn is_context_free(&self) -> bool {
        self.productions().iter().all(|p| p.head().is_some())
    }
}

/// A grammar that can perform derivations
pub trait Derivation: Grammar {
    /// Perform one derivation step on a sentential form
    /// Returns all possible results (could be multiple for non-deterministic grammars)
    fn derive_step(
        &self,
        sentential_form: &[Symbol<Self::NonTerminal, Self::Terminal>],
    ) -> Vec<Vec<Symbol<Self::NonTerminal, Self::Terminal>>>;

    /// Check if a string can be derived from the start symbol
    fn derives(&self, target: &[Self::Terminal]) -> bool;
}

/// Base trait for finite automatons (DFAs and NFAs)
pub trait FiniteAutomaton  {
    type State;
    type Symbol;

    fn is_accept_state(&self, state: &Self::State) -> bool;
}

/// A deterministic finite automaton
pub trait DFA : FiniteAutomaton  {
    fn initial_state(&self) -> &Self::State;
    fn transition(&self, state: &Self::State, symbol: &Self::Symbol) -> Self::State;
}

/// A non-deterministic finite automaton (supports epsilon transitions)
pub trait NFA : FiniteAutomaton  {
    fn initial_states(&self) -> &[Self::State];

    /// Get all possible next states
    /// - `Some(symbol)`: transitions on the given symbol
    /// - `None`: epsilon (ε) transitions
    fn transitions(&self, state: &Self::State, symbol: Option<&Self::Symbol>) -> Vec<Self::State>;
}

// Blanket implementation for DFA Language recognition
impl<A: DFA> Language for A {
    type Symbol = A::Symbol;

    fn recognizes(&self, input: &[Self::Symbol]) -> bool {
        let mut input_iter = input.iter();

        let mut state = if let Some(symbol) = input_iter.next() {
            self.transition(self.initial_state(), symbol)
        } else {
            return self.is_accept_state(self.initial_state())
        };

       for symbol in input_iter { state = self.transition(&state, symbol) }

        self.is_accept_state(&state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_equality() {
        let t1 = Symbol::Terminal('a');
        let t2 = Symbol::Terminal('a');
        let t3 = Symbol::Terminal('b');
        let nt1 = Symbol::NonTerminal("S".to_string());
        let nt2 = Symbol::NonTerminal("S".to_string());

        assert_eq!(t1, t2);
        assert_ne!(t1, t3);
        assert_eq!(nt1, nt2);
        assert_ne!(t1, nt1);
    }

    #[test]
    fn test_symbol_hash_map_usage() {
        use std::collections::HashMap;
        let mut m = HashMap::new();
        m.insert(Symbol::Terminal('a'), 1);
        m.insert(Symbol::NonTerminal("S".to_string()), 2);

        assert_eq!(m.get(&Symbol::Terminal('a')), Some(&1));
        assert_eq!(m.get(&Symbol::NonTerminal("S".to_string())), Some(&2));
    }

    struct BinaryAlphabet;

    impl Alphabet for BinaryAlphabet {
        type Symbol = char;

        fn symbols(&self) -> &[Self::Symbol] {
            &['0', '1']
        }

        fn contains(&self, symbol: &Self::Symbol) -> bool {
            matches!(symbol, '0' | '1')
        }
    }

    #[test]
    fn test_alphabet() {
        let alphabet = BinaryAlphabet;

        assert!(alphabet.contains(&'0'));
        assert!(alphabet.contains(&'1'));
        assert!(!alphabet.contains(&'2'));
        assert!(!alphabet.contains(&'a'));
    }

    #[test]
    fn test_alphabet_symbols_shape() {
        let alphabet = BinaryAlphabet;
        assert_eq!(alphabet.symbols(), &['0', '1']);
    }


    #[derive(Debug, Clone, PartialEq, Eq)]
    struct TestProduction {
        lhs: Vec<Symbol<String, char>>,
        rhs: Vec<Symbol<String, char>>,
    }

    impl Production for TestProduction {
        type NonTerminal = String;
        type Terminal = char;

        fn lhs(&self) -> &[Symbol<Self::NonTerminal, Self::Terminal>] {
            &self.lhs
        }

        fn rhs(&self) -> &[Symbol<Self::NonTerminal, Self::Terminal>] {
            &self.rhs
        }
    }

    #[test]
    fn test_head_empty_lhs_and_terminal_head() {
        let empty = TestProduction { lhs: vec![], rhs: vec![] };
        assert_eq!(empty.head(), None);

        let terminal_head = TestProduction {
            lhs: vec![Symbol::Terminal('a')],
            rhs: vec![Symbol::Terminal('a')],
        };
        assert_eq!(terminal_head.head(), None);
    }

    #[test]
    fn test_context_free_production() {
        // S -> aSb (context-free)
        let cf_prod = TestProduction {
            lhs: vec![Symbol::NonTerminal("S".to_string())],
            rhs: vec![
                Symbol::Terminal('a'),
                Symbol::NonTerminal("S".to_string()),
                Symbol::Terminal('b'),
            ],
        };

        assert_eq!(cf_prod.head(), Some(&"S".to_string()));
    }

    #[test]
    fn test_context_sensitive_production() {
        // aS -> aSb (context-sensitive, not context-free)
        let cs_prod = TestProduction {
            lhs: vec![
                Symbol::Terminal('a'),
                Symbol::NonTerminal("S".to_string()),
            ],
            rhs: vec![
                Symbol::Terminal('a'),
                Symbol::NonTerminal("S".to_string()),
                Symbol::Terminal('b'),
            ],
        };

        assert_eq!(cs_prod.head(), None); // Not context-free
    }

    struct TestGrammar {
        start: String,
        productions: Vec<TestProduction>,
    }

    impl Grammar for TestGrammar {
        type NonTerminal = String;
        type Terminal = char;
        type Production = TestProduction;

        fn start_symbol(&self) -> &Self::NonTerminal {
            &self.start
        }

        fn productions(&self) -> &[Self::Production] {
            &self.productions
        }
    }

    #[test]
    fn test_is_context_free() {
        let cfg = TestGrammar {
            start: "S".to_string(),
            productions: vec![
                TestProduction {
                    lhs: vec![Symbol::NonTerminal("S".to_string())],
                    rhs: vec![Symbol::Terminal('a')],
                },
            ],
        };

        assert!(cfg.is_context_free());

        let csg = TestGrammar {
            start: "S".to_string(),
            productions: vec![
                TestProduction {
                    lhs: vec![
                        Symbol::Terminal('a'),
                        Symbol::NonTerminal("S".to_string()),
                    ],
                    rhs: vec![Symbol::Terminal('a')],
                },
            ],
        };

        assert!(!csg.is_context_free());
    }

    #[test]
    fn test_is_context_free_mixed() {
        let g = TestGrammar {
            start: "S".into(),
            productions: vec![
                // CF
                TestProduction {
                    lhs: vec![Symbol::NonTerminal("S".into())],
                    rhs: vec![Symbol::Terminal('a')],
                },
                // Not CF
                TestProduction {
                    lhs: vec![Symbol::Terminal('a'), Symbol::NonTerminal("S".into())],
                    rhs: vec![Symbol::Terminal('a')],
                },
            ],
        };
        assert!(!g.is_context_free());
    }

    #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
    enum SimpleState { Q0, Q1}

    struct EndsWithB;

    impl FiniteAutomaton for EndsWithB {
        type State = SimpleState;
        type Symbol = char;

        fn is_accept_state(&self, state: &Self::State) -> bool {
            *state == SimpleState::Q1
        }
    }

    impl DFA for EndsWithB {
        fn initial_state(&self) -> &Self::State { &SimpleState::Q0 }
        fn transition(&self, state: &Self::State, symbol: &Self::Symbol) -> Self::State {
            match (state, symbol) {
                (SimpleState::Q0, 'b') => SimpleState::Q1,
                (SimpleState::Q0, _) => SimpleState::Q0,
                (SimpleState::Q1, 'b') => SimpleState::Q1,
                (SimpleState::Q1, _) => SimpleState::Q0,
            }
        }
    }

    #[test]
    fn test_dfa_accepts_strings_ending_in_b() {
        let dfa = EndsWithB;

        assert!(dfa.recognizes(&['b']));
        assert!(dfa.recognizes(&['👍', 'b']));
        assert!(dfa.recognizes(&['a', 'c', 'b']));
        assert!(dfa.recognizes(&['z', 'b']));
    }

    #[test]
    fn test_dfa_rejects_strings_not_ending_in_b() {
        let dfa = EndsWithB;

        assert!(!dfa.recognizes(&['a']));
        assert!(!dfa.recognizes(&['🤔', 'a']));
        assert!(!dfa.recognizes(&['a', 'b', 'c']));
    }

    #[test]
    fn test_dfa_empty_string() {
        let dfa = EndsWithB;
        assert!(!dfa.recognizes(&[]));
    }

}