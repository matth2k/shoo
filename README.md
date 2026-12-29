![](https://github.com/matth2k/shoo/actions/workflows/rust.yml/badge.svg)
[![Docs](https://img.shields.io/badge/docs-github--pages-blue)](https://matth2k.github.io/shoo/)
[![crates.io](https://img.shields.io/badge/crates.io-github--pages-blue)](https://crates.io/crates/shoo)

# Shoo: A Library for Blackjack trainer development

## Description

Shoo is a Rust library to assist in creating your own blackjack trainer or game. For example, I was able to recreate some basic evidence that card counting works:

![Counting versus ploppy](result.svg)

This simulation was ran with a $100k bankroll for both players and a bet spread from $1-$160 dollars for the AP. You can check out the [example code](examples/simulator.rs) for more detail on the exact betting.

I was also able to create a basic, animated OpenGL game called [mattjack](https://github.com/matth2k/mattjack):

![Mattjack](https://raw.githubusercontent.com/matth2k/mattjack/refs/heads/main/assets/screenshot.png)

Try the game with `cargo install mattjack`.

## Getting Started w/ The Data Types

Below is a minimal example just to get you started with manipulating blackjack hands:

```rust
use shoo::{Card, Hand, Rank, Suit};

#[test]
fn test_hand() {
    let mut hand = Hand::default();
    hand.insert(Card::new(Suit::Spade, Rank::Ace));
    hand.insert(Card::new(Suit::Heart, Rank::King));
    assert!(hand.value().is_some());
    assert!(hand.blackjack());
}

```

## Building a Strategy Simulator

With the `Strategy` trait and `Simulator` struct, you can test and compare how strategies perform at the blackjack table. Let's try two different strategies: `AlwaysStand` and `SometimesHit`

```rust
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
```

A better strategy would use hitting, splitting, doubling of course. Here is something that is better than always standing:

```rust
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
```

If you want to simulate advantage play, a.k.a. card counting, you should add that within the `process()` hook. After every hand, the strategy can inspect the winning/losing hands and the dealer hand. It is as simple as adding a card counter as a member field. You can even vary how many hands you want to play in `bet()`. I will leave those strategy implementations as an exercise to the reader. But the [docs](https://matth2k.github.io/shoo/shoo/index.html) should be a good start. To complete the example, you can run these strategies at the table:

```rust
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
```

## Limitations

Most features of Blackjack rulesets are modeled by this application. You can take a look at the Blackjack rules modeled [here](https://matth2k.github.io/shoo/shoo/struct.Rules.html). However, the accuracy of simulation is the sole responsibility of the user.
