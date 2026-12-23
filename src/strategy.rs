/*!

  Simulate a blackjack strategy

*/

use crate::table::{Outcome, Table};
use crate::{Bet, Card, Hand, Rank};

/// The action a blackjack player can take
#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum Decision {
    /// Hit
    Hit,
    /// Stand
    Stand,
    /// Double down
    Double,
    /// Split
    Split,
    /// Surrender
    Surrender,
}

/// Covers the variants of Blackjack
#[derive(Debug, Clone, PartialEq)]
pub struct Rules {
    /// The number of decks in the shoe
    pub num_decks: usize,
    /// Stand on all seventeens
    pub s17: bool,
    /// Blackjack payout
    pub blackjack_payout: (usize, usize),
    /// Offers insurance with 2:1 payout
    pub offers_insurance: bool,
    /// The max number of hands a player can have
    pub max_no_hands: usize,
    /// Deck penetration (0.0-0.85)
    pub penetration: f32,
    /// penetration is normally random
    pub random_penetration: bool,
    /// Late surrender is offered
    pub late_surrender: bool,
    /// The splittable cards
    pub splittable: Vec<Rank>,
    /// Hands that can be doubled
    pub doubleable: Vec<u8>,
    /// Max level of splitting
    pub max_split_level: usize,
    /// Allow aces to be split again
    pub resplit_aces: bool,
    /// Allow a double after a split
    pub double_after_split: bool,
    /// Split aces only can draw one card
    pub split_aces_one_card: bool,
}

impl Rules {
    /// Returns the rules used in Pennsylvania
    pub fn pennsylvania(
        num_decks: usize,
        penetration: f32,
        max_split_level: usize,
        max_no_hands: usize,
    ) -> Self {
        Self {
            num_decks,
            s17: true,
            blackjack_payout: (3, 2),
            offers_insurance: true,
            max_no_hands,
            penetration,
            random_penetration: false,
            splittable: vec![
                Rank::Ace,
                Rank::Two,
                Rank::Three,
                Rank::Four,
                Rank::Five,
                Rank::Six,
                Rank::Seven,
                Rank::Eight,
                Rank::Nine,
                Rank::Ten,
                Rank::Jack,
                Rank::Queen,
                Rank::King,
            ],
            doubleable: vec![
                2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
            ],
            max_split_level,
            resplit_aces: false,
            double_after_split: true,
            split_aces_one_card: true,
            late_surrender: true,
        }
    }

    /// Returns true if the hand can be split against the rules
    pub fn can_split(&self, hand: &Hand) -> bool {
        if !hand.is_pair() {
            return false;
        }

        let front = hand.first().unwrap();
        self.splittable.contains(&front.rank())
            && hand.split_level() < self.max_split_level
            && !(front.is_ace() && !self.resplit_aces && hand.split_level() > 0)
    }

    /// Returns true if the hand can be doubled against the rules
    pub fn can_double(&self, hand: &Hand) -> bool {
        let Some(v) = hand.value() else {
            return false;
        };

        hand.len() == 2
            && self.doubleable.contains(&v)
            && (self.double_after_split || hand.split_level() == 0)
    }

    /// Returns true if the hand can be surrendered against the rules
    pub fn can_surrender(&self, hand: &Hand) -> bool {
        hand.len() == 2 && self.late_surrender
    }

    /// Returns true if the hand is forced to stand (like splitting aces)
    pub fn must_stand(&self, hand: &Hand) -> bool {
        self.split_aces_one_card
            && hand.len() > 1
            && hand.split_level() > 0
            && hand.first().is_some_and(|c| c.is_ace())
    }
}

impl Default for Rules {
    fn default() -> Self {
        Rules::pennsylvania(6, 0.7, 4, 4)
    }
}

/// Betting and game actions needed from the player side
pub trait Strategy: std::fmt::Display {
    /// Place a series of bets/hands in the current context
    fn bet(&self) -> Vec<Bet>;

    /// Take an insurance bet
    fn insure(&self) -> Option<Bet> {
        None
    }

    /// A hook called before the first decision is requested.
    fn dealt_hand(&mut self, _hand: &Hand, _upcard: Card) {}

    /// Make a choice based on the current `hand` and `upcard`.
    /// Returning [None] means the strategy is still undecided.
    /// The last call to `decide()` occurs when either the player (1) stands, (2) surrenders, (3) doubles, (4) busts, or (5) otherwise cannot draw a card (RSA rule).
    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision>;

    /// Process the outcomes of all the hands from all players in the last iteration.
    fn process(&mut self, hands: &[Hand], dealer: &Hand, outcomes: &[Outcome]);

    /// Hook for when the cards are shuffled for advantage play.
    fn shoe_shuffled(&mut self) {}
}

impl Strategy for Box<dyn Strategy> {
    fn bet(&self) -> Vec<Bet> {
        self.as_ref().bet()
    }

    fn insure(&self) -> Option<Bet> {
        self.as_ref().insure()
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        self.as_mut().decide(hand, upcard)
    }

    fn process(&mut self, hands: &[Hand], dealer: &Hand, outcomes: &[Outcome]) {
        self.as_mut().process(hands, dealer, outcomes)
    }

    fn shoe_shuffled(&mut self) {
        self.as_mut().shoe_shuffled()
    }
}

/// Run a blackjack strategy. Invalid doubles fall back to hits, splits to stands, and surrenders to hits.
/// Invalid bets are ignored.
/// # Examples
///
/// ## Run 10 hands in the sim
/// ```
/// use shoo::{Bet, PABasicStrategy, Rules, Simulator};
///
/// // Create a simulator with a strategy, bankroll, and rules
/// let mut simulator = Simulator::new(
///     PABasicStrategy::new(vec![Bet::from(5)]),
///     Bet::from(10000),
///     Rules::default(),
/// );
///
/// // Run the entire simulation for 10 hands in a row
/// let results = simulator.simulate(10);
/// assert_eq!(results.len(), 11); // Initial plus 10 hands
/// assert_eq!(results[0].len(), 1); // Only one strategy
/// let fin = results[10][0];
/// println!("Start {}, end {}", 10000, fin);
/// ```
///
/// ## Run a hand step-by-step
/// ```
/// use shoo::{Bet, PABasicStrategy, Rules, Simulator};
///
/// // Create a simulator with a strategy, bankroll, and rules
/// let mut simulator = Simulator::new(
///     PABasicStrategy::new(vec![Bet::from(5)]),
///     Bet::from(10000),
///     Rules::default(),
/// );
///
/// // Run the simulation step-by-step
/// let outcomes = simulator.deal_hand();
///
/// if outcomes.is_some() {
///     println!("Dealer or player had blackjack");
/// }
///
/// let player = simulator.get_strategy_mut(0);
/// // TODO(user): Users can pause the simulation between decisions.
///
/// // Probe the strategy for decisions until this hand is finished
/// while simulator.continue_hand().is_none() {
///     // Feel free to inspect the state of the user between decisions
/// }
/// assert!(!simulator.hand_in_progress());
/// ```
pub struct Simulator<T: Strategy> {
    /// The strategies to run
    strategies: Vec<T>,
    /// The bankrolls per stategy
    bankrolls: Vec<Bet>,
    /// The blackjack table to play on
    table: Table,
    /// The rules of the game
    rules: Rules,
    /// Current spot at play
    current_spot: usize,
    /// All the spots at play
    spots: Vec<usize>,
    /// Current outcomes we are working on
    outcomes: Vec<Outcome>,
    /// Current bets we are wagering with. (strat, amt) pairs
    bets: Vec<(usize, Bet)>,
}

/// A simulator that can run differently typed strategies.
pub type DynSimulator = Simulator<Box<dyn Strategy>>;

impl DynSimulator {
    /// Create a new simulator with the given strategy and bankroll.
    /// Boxes allow the strategy to host multiple types of strategies.
    pub fn new_boxed<S: Strategy + 'static>(strategy: S, bankroll: Bet, rules: Rules) -> Self {
        Simulator::new(Box::new(strategy), bankroll, rules)
    }

    /// Add an additional strategy to the simulator
    /// This boxes the strategy to allow the simulator to host multiple strategies of different types.
    pub fn insert_boxed<S: Strategy + 'static>(&mut self, strategy: S, bankroll: Bet) {
        self.insert(Box::new(strategy), bankroll);
    }
}

impl<T: Strategy> Simulator<T> {
    /// Create a new simulator with the given strategy and bankroll
    ///
    /// # See also
    ///
    /// * [`DynSimulator`] an alias to simulators using different types of strategies simultaneously
    /// * [`Simulator::new_boxed`] creating the [DynSimulator] type
    pub fn new(strategy: T, bankroll: Bet, rules: Rules) -> Self {
        let bankrolls = vec![bankroll];
        let pen_dev = if rules.random_penetration {
            Some(0.1)
        } else {
            None
        };
        let table = Table::new(rules.num_decks, rules.penetration, pen_dev);
        let strategies = vec![strategy];
        Self {
            strategies,
            bankrolls,
            table,
            rules,
            current_spot: 0,
            spots: Vec::new(),
            outcomes: Vec::new(),
            bets: Vec::new(),
        }
    }

    /// Add an additional strategy to the simulator
    ///
    /// # See also
    ///
    /// * [`DynSimulator`] an alias to simulators using different types of strategies simultaneously
    /// * [`Simulator::insert_boxed`] adding to the [DynSimulator] type
    pub fn insert(&mut self, strategy: T, bankroll: Bet) {
        self.bankrolls.push(bankroll);
        self.strategies.push(strategy);
    }

    /// Update the bankroll and let strategies process the outcomes
    fn process_outcomes(&mut self) -> Vec<Outcome> {
        let hands: Vec<Hand> = self
            .spots
            .iter()
            .map(|s| self.table.player_hand(*s).clone())
            .collect();
        for strat in &mut self.strategies {
            strat.process(&hands, self.table.dealer_hand(), &self.outcomes);
        }

        let res = self.update_bankroll();
        self.spots.clear();
        self.table.clear_hands();
        res
    }

    /// Add or subtract for the bankrolls
    fn update_bankroll(&mut self) -> Vec<Outcome> {
        let (n, d) = self.rules.blackjack_payout;
        let bets = self.bets.clone();
        let outcomes = self.outcomes.clone();
        for ((strat, bet), outcome) in bets.into_iter().zip(&outcomes) {
            match outcome {
                Outcome::Win => self.bankrolls[strat] += bet * 2,
                Outcome::Lose => {}
                Outcome::Blackjack => self.bankrolls[strat] += (bet * (n + d)) / d,
                Outcome::Push => self.bankrolls[strat] += bet,
                Outcome::Forfeit => self.bankrolls[strat] += bet / 2,
            }
        }
        self.bets.clear();
        self.outcomes.clear();
        outcomes
    }

    /// Returns true if a hand is in progress
    pub fn hand_in_progress(&self) -> bool {
        !self.bets.is_empty()
    }

    /// Returns a reference to the ith strategy
    ///
    /// # Panics
    /// If `i` is out of bounds
    pub fn get_strategy(&mut self, i: usize) -> &T {
        &self.strategies[i]
    }

    /// Returns the bankroll state of the ith strategy
    ///
    /// # Panics
    /// If `i` is out of bounds
    pub fn get_bankroll(&self, i: usize) -> &Bet {
        &self.bankrolls[i]
    }

    /// Returns a mutable reference to the ith strategy
    ///
    /// # Panics
    /// If `i` is out of bounds
    pub fn get_strategy_mut(&mut self, i: usize) -> &mut T {
        &mut self.strategies[i]
    }

    /// Start a new hand simulation.
    /// This prompts the strategies to make their bets.
    /// Returns [Some] if the game instantly ends (blackjack, no bets)
    ///
    /// # Panics
    /// If a hand was already started
    pub fn deal_hand(&mut self) -> Option<Vec<Outcome>> {
        let mut bets = Vec::new();
        for (i, strat) in self.strategies.iter().enumerate() {
            for bet in strat.bet().into_iter().take(self.rules.max_no_hands) {
                if self.bankrolls[i] >= bet {
                    self.bankrolls[i] -= bet.clone();
                    bets.push((i, bet));
                }
            }
        }

        if bets.is_empty() {
            return Some(Vec::new());
        }

        if !self.bets.is_empty() {
            panic!("Cannot start a new hand while another is in progress");
        }

        self.bets = bets;

        // Register the initial bettingspots
        self.spots = self
            .bets
            .iter()
            .map(|_| self.table.get_spot())
            .collect::<Vec<_>>();

        if self.table.deal() {
            for strat in self.strategies.iter_mut() {
                strat.shoe_shuffled();
            }
        }

        let mut insurance_bets: Vec<(usize, Bet)> = Vec::new();
        if self.table.upcard().is_some_and(|c| c.is_ace()) && self.rules.offers_insurance {
            for (i, strat) in self.strategies.iter().enumerate() {
                if let Some(bet) = strat.insure()
                    && self.bankrolls[i] >= bet
                {
                    self.bankrolls[i] -= bet.clone();
                    insurance_bets.push((i, bet));
                }
            }
        }

        let upcard = self.table.upcard().unwrap();
        for (spot, (strat, _)) in self.spots.iter().zip(self.bets.iter()) {
            let hand = self.table.player_hand(*spot);
            self.strategies[*strat].dealt_hand(hand, upcard);
        }

        self.outcomes = vec![Outcome::Push; self.table.num_spots()];

        if self.table.peek() {
            for (strat, bet) in insurance_bets {
                self.bankrolls[strat] += bet * 3;
            }

            for (spot, outcome) in self.spots.iter().zip(self.outcomes.iter_mut()) {
                *outcome = self.table.get_outcome(*spot);
            }

            return Some(self.process_outcomes());
        } else {
            for (spot, outcome) in self.spots.iter().zip(self.outcomes.iter_mut()) {
                if self.table.player_hand(*spot).blackjack() {
                    *outcome = Outcome::Blackjack;
                }
            }
        }

        self.current_spot = 0;
        None
    }

    /// Continues the dealt hand in its current state. Will recall the last strategy that is making a decision.
    /// Returns [Some] if the hand is finished. Returns [None] if the hand is still waiting on a player/strategy decision.
    ///
    /// # See also
    ///
    /// * [`Strategy::decide`] for the decision this method depends on
    /// * [`Simulator::deal_hand`] to start a hand
    pub fn continue_hand(&mut self) -> Option<Vec<Outcome>> {
        if self.bets.is_empty() {
            return Some(Vec::new());
        }

        let upcard = self.table.upcard().unwrap();

        'outer: loop {
            let mut new_bets = Vec::new();
            let mut new_spots: Vec<usize> = Vec::new();

            debug_assert_eq!(self.spots.len(), self.outcomes.len());
            debug_assert_eq!(self.spots.len(), self.bets.len());

            'inner: for (k, (((strat, bet), outcome), spot)) in self
                .bets
                .iter_mut()
                .zip(self.outcomes.iter_mut())
                .zip(self.spots.iter())
                .enumerate()
                .skip(self.current_spot)
            {
                'deciding: while let hand = self.table.player_hand(*spot)
                    && !hand.busted()
                {
                    self.current_spot = k;

                    if self.rules.must_stand(hand) {
                        self.strategies[*strat].decide(self.table.player_hand(*spot), upcard);
                        break 'deciding;
                    }

                    match self.strategies[*strat].decide(hand, upcard)? {
                        Decision::Double
                            if self.bankrolls[*strat] >= *bet && self.rules.can_double(hand) =>
                        {
                            self.bankrolls[*strat] -= bet.clone();
                            *bet = bet.clone() * 2;
                            self.table.player_hit(*spot);
                            if self.table.player_hand(*spot).busted() {
                                *outcome = self.table.get_outcome(*spot);
                            }
                            self.strategies[*strat].decide(self.table.player_hand(*spot), upcard);
                            break 'deciding;
                        }
                        Decision::Surrender if self.rules.can_surrender(hand) => {
                            *outcome = Outcome::Forfeit;
                            break 'deciding;
                        }
                        Decision::Split
                            if self.bankrolls[*strat] >= *bet
                                && self.rules.can_split(hand)
                                && let Some((_, other)) = self.table.player_split(*spot) =>
                        {
                            self.bankrolls[*strat] -= bet.clone();
                            new_spots.push(other);
                            new_bets.push((*strat, bet.clone()));
                            self.current_spot = k;
                            break 'inner;
                        }
                        Decision::Hit | Decision::Double | Decision::Surrender => {
                            self.table.player_hit(*spot);
                            if self.table.player_hand(*spot).busted() {
                                self.strategies[*strat]
                                    .decide(self.table.player_hand(*spot), upcard);
                                *outcome = self.table.get_outcome(*spot);
                            }
                        }
                        Decision::Stand | Decision::Split => {
                            break 'deciding;
                        }
                    }
                }
            }

            if new_bets.is_empty() {
                break 'outer;
            }

            let insert_index = self.current_spot + 1;
            for _ in 0..new_bets.len() {
                self.outcomes.insert(insert_index, Outcome::Push);
            }
            self.bets.splice(insert_index..insert_index, new_bets);
            self.spots.splice(insert_index..insert_index, new_spots);
        }

        self.table.flip_hole();
        if self.outcomes.iter().any(|&outcome| {
            !matches!(
                outcome,
                Outcome::Lose | Outcome::Forfeit | Outcome::Blackjack
            )
        }) {
            while let Some(v) = self.table.dealer_value()
                && (v < 17 || (v == 17 && self.table.dealer_hand().is_soft() && !self.rules.s17))
            {
                self.table.dealer_hit();
            }
        }

        for (spot, outcome) in self
            .spots
            .iter()
            .zip(self.outcomes.iter_mut())
            .filter(|(_, o)| !matches!(o, Outcome::Lose | Outcome::Forfeit | Outcome::Blackjack))
        {
            *outcome = self.table.get_outcome(*spot);
        }

        Some(self.process_outcomes())
    }

    /// Simulate the strategy for a number of iterations. If a strategy decides [None], the sim is exited.
    /// Returns the bankroll state at each iter. `vec[t][i]` is the bankroll state of strategy `i` at iteration `t`.
    pub fn simulate(&mut self, iter_max: usize) -> Vec<Vec<usize>> {
        let mut hist = Vec::new();
        hist.push(self.bankrolls.iter().map(|b| b.units()).collect::<Vec<_>>());

        for _ in 0..iter_max {
            self.deal_hand();
            self.continue_hand();
            hist.push(self.bankrolls.iter().map(|b| b.units()).collect::<Vec<_>>());
            if self.hand_in_progress() {
                return hist;
            }
        }

        hist
    }

    /// Returns the rules of the game
    pub fn rules(&self) -> &Rules {
        &self.rules
    }
}

/// Basic strategy for PA blackjack variants
///
/// # See
/// - [Rules::pennsylvania]
#[derive(Clone)]
pub struct PABasicStrategy {
    /// Bets to place
    bets: Vec<Bet>,
}

impl std::fmt::Display for PABasicStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PABasicStrategy")
    }
}

impl PABasicStrategy {
    /// Create a new PA basic strategy with the given bets
    pub fn new(bets: Vec<Bet>) -> Self {
        Self { bets }
    }
}

impl PABasicStrategy {
    /// Returns true if the hand should be split
    fn decide_pair(rank: u8, upcard: u8) -> bool {
        matches!(
            (rank, upcard),
            (11, _) | (9, 8..=9) | (8, _) | (7, 7) | (6..=9, 2..=6) | (4, 5..=6) | (2..=3, 2..=7)
        )
    }

    fn decide_soft(hand: &Hand, upcard: u8) -> Decision {
        let Some(val) = hand.value() else {
            return Decision::Stand;
        };

        let remainder = val - 11;

        match (remainder, upcard) {
            (8..=10, _) => Decision::Stand,
            (7, 2 | 7 | 8) => Decision::Stand,
            (7, 3..=6) if hand.len() == 2 => Decision::Double,
            (7, 3..=6) => Decision::Stand,
            (6, 3..=6) => Decision::Double,
            (5 | 4, 4..=6) => Decision::Double,
            (3 | 2, 5 | 6) => Decision::Double,
            _ => Decision::Hit,
        }
    }

    fn decide_hard(hand: &Hand, upcard: u8) -> Decision {
        let Some(val) = hand.value() else {
            return Decision::Stand;
        };

        match (val, upcard) {
            (17..=21, _) => Decision::Stand,
            (16, 9..=11) => Decision::Surrender,
            (15, 10) => Decision::Surrender,
            (13..=16, 2..=6) => Decision::Stand,
            (12, 4..=6) => Decision::Stand,
            (11, 10) => Decision::Double,
            (11 | 10, 2..=9) => Decision::Double,
            (9, 3..=6) => Decision::Double,
            _ => Decision::Hit,
        }
    }
}

impl Strategy for PABasicStrategy {
    fn bet(&self) -> Vec<Bet> {
        self.bets.clone()
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        if hand.is_pair()
            && Self::decide_pair(hand.first().unwrap().max_value(), upcard.max_value())
        {
            return Some(Decision::Split);
        }

        if hand.is_soft() {
            return Some(Self::decide_soft(hand, upcard.max_value()));
        }

        Some(Self::decide_hard(hand, upcard.max_value()))
    }

    fn process(&mut self, _hands: &[Hand], _dealer: &Hand, _outcomes: &[Outcome]) {
        // No internal state to change
    }
}
