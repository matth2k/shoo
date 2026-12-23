use shoo::{Bet, Card, Hand, Rank, table::Outcome};
use shoo::{Decision, Strategy};
use std::fmt::Display;

/// You should be watching no-bust blackjack on Bluff's Youtube channel
pub struct AlwaysStand;

impl Display for AlwaysStand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AlwaysStand")
    }
}

impl Strategy for AlwaysStand {
    fn bet(&self) -> Vec<Bet> {
        vec![Bet::from(shoo::Chip::Five); 2]
    }

    fn decide(&mut self, _hand: &Hand, _upcard: Card) -> Option<Decision> {
        Some(Decision::Stand)
    }

    fn process(&mut self, _hands: &[Hand], _dealer: &Hand, _outcomes: &[Outcome]) {}
}

/// This is a bad strategy that any good strategy can beat.
pub struct Ploppy;

impl Display for Ploppy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Ploppy")
    }
}

impl Ploppy {
    fn strat(&self, hand: &Hand, upcard: Card) -> Decision {
        match hand.value() {
            Some(11) | Some(10) if !matches!(upcard.rank(), Rank::Ace | Rank::Ten) => {
                Decision::Double
            }
            Some(v) if v <= 16 && hand.is_pair() && upcard.max_value() <= 6 => Decision::Split,
            Some(v) if v <= 11 => Decision::Hit,
            Some(v) if v <= 16 && upcard.max_value() >= 7 => Decision::Hit,
            _ => Decision::Stand,
        }
    }
}

impl Strategy for Ploppy {
    fn bet(&self) -> Vec<Bet> {
        vec![Bet::from(shoo::Chip::Five); 2]
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        Some(self.strat(hand, upcard))
    }

    fn process(&mut self, _hands: &[Hand], _dealer: &Hand, _outcomes: &[Outcome]) {}
}

use shoo::{Rules, Simulator};

fn main() {
    // Bankroll of 10k units
    let bankroll: Bet = Bet::from(10000);
    // Get default PA ruleset (num_decks, pen, surrender, etc..)
    let rules: Rules = Rules::default();
    // Create a simulator with a strategy, bankroll, and rules
    let mut simulator = Simulator::new_boxed(AlwaysStand, bankroll.clone(), rules);
    // Add a second strategy with its own bankroll
    simulator.insert_boxed(Ploppy, bankroll);

    // Run a simulation with max number of games
    let res = simulator.simulate(50000);

    // res[t][i] is the bankroll state of strategy `i` at iteration `t`
    for (t, amt) in res.iter().enumerate() {
        if amt[0] < 5 || amt[1] < 5 {
            break;
        }
        eprintln!("Hand {}:\tNo-Bust {} - {} Ploppy", t, amt[0], amt[1]);
    }
}
