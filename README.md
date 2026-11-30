![](https://github.com/matth2k/shoo/actions/workflows/rust.yml/badge.svg)
[![Docs](https://img.shields.io/badge/docs-github--pages-blue)](https://matth2k.github.io/shoo/)
[![crates.io](https://img.shields.io/badge/crates.io-github--pages-blue)](https://crates.io/crates/shoo)

# Shoo: A Library for Blackjack training

## Description

This is a Rust library to assist in creating your own blackjack trainer or game. For example, I was able to recreate some basic evidence that card counting works:

![Counting versus ploppy](result.svg)

This is with a $100k bankroll for both players and a bet spread from $1-$160 dollars for the AP. You can check out the [example code](examples/simulator.rs) for more detail on the exact betting.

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
use shoo::strategy::{Decision, Strategy};
use shoo::{Bet, Card, Hand, Rank, table::Outcome};
use std::fmt::Display;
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

    fn insure(&self) -> Option<Bet> {
        None
    }

    fn decide(&mut self, _hand: &Hand, _upcard: Card) -> Option<Decision> {
        Some(Decision::Stand)
    }

    fn process(&mut self, _hands: &[Hand], _dealer: &Hand, _outcomes: &[Outcome]) {}

    fn shoe_shuffled(&mut self) {}
}
```

A better strategy would use hitting, splitting, doubling of course. Here is something that is vaguely close to basic strategy without counting:

```rust
pub struct SometimesHit;

impl Display for SometimesHit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SometimesHit")
    }
}

impl Strategy for SometimesHit {
    fn bet(&self) -> Vec<Bet> {
        vec![Bet::from(shoo::Chip::Five); 2]
    }

    fn insure(&self) -> Option<Bet> {
        None
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        match hand.value() {
            Some(11) | Some(10) if !matches!(upcard.rank(), Rank::Ace | Rank::Ten) => {
                Some(Decision::Double)
            }
            Some(v) if v <= 16 && hand.is_pair() && upcard.rank() <= Rank::Six => {
                Some(Decision::Split)
            }
            Some(v) if v <= 11 => Some(Decision::Hit),
            Some(v) if v <= 16 && upcard.rank() >= Rank::Seven => Some(Decision::Hit),
            _ => Some(Decision::Stand),
        }
    }

    fn process(&mut self, _hands: &[Hand], _dealer: &Hand, _outcomes: &[Outcome]) {}

    fn shoe_shuffled(&mut self) {}
}
```

If you want to simulate advantage play, a.k.a. card counting, you should add that within the `process()` hook. After every hand, the strategy can inspect the winning/losing hands and the dealer hand. Here you would consume the individual cards and add them to the running count. It is as simple as adding a card counter member field. You can even vary how many hands you want to play in `bet()`. I will leave those strategy implementations as an exercise to the reader. Lastly, you can simulate these strategies at a table:

```rust
use shoo::strategy::{Rules, Simulator};

fn main() {
    // Bankroll of 10k units
    let bankroll: Bet = Bet::from(10000);
    // Get default PA ruleset (num_decks, pen, surrender, etc..)
    let rules: Rules = Rules::default();
    // Create a simulator with a strategy, bankroll, and rules
    let mut simulator = Simulator::new_boxed(AlwaysStand, bankroll.clone(), rules);
    // Add a second strategy with its own bankroll
    simulator.insert_boxed(SometimesHit, bankroll);

    // Run a simulation with max number of games
    let res = simulator.simulate(50000);

    // res[t][i] is the bankroll state of strategy `i` at iteration `t`
    eprintln!("{:?}", res);
}

```

## Limitations

Most features of Blackjack rulesets are modeled by this application. You can take a look at the Blackjack rules modeled [here](https://matth2k.github.io/shoo/shoo/strategy/struct.Rules.html). However, the accuracy of simulation is the sole responsibility of the user.
