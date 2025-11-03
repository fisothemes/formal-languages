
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

        while let Some(symbol) = input_iter.next() {
            state = self.transition(&state, symbol)
        }

        self.is_accept_state(&state)
    }
}