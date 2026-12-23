use shoo::shoe::{Counter, HiLoCounter};
use shoo::{Bet, Card, Hand, Rank, table::Outcome};
use shoo::{Decision, PABasicStrategy, Rules, Simulator, Strategy};
use std::fmt::Display;

/// Use strategy for PA BJ with no deviations and a HiLo betting system
pub struct APStrategy {
    counter: HiLoCounter,
    inner: PABasicStrategy,
}

impl Display for APStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "APStrategy")
    }
}

impl Strategy for APStrategy {
    fn bet(&self) -> Vec<Bet> {
        match self.counter.count() {
            c if c < 1.0 => vec![Bet::from(shoo::Chip::One); 1],
            c if c < 2.0 => vec![Bet::from(shoo::Chip::Five) * 4; 2],
            c if c < 3.0 => vec![Bet::from(shoo::Chip::Five) * 8; 2],
            c if c < 12.0 => vec![Bet::from(shoo::Chip::Five) * 16; 2],
            _ => vec![Bet::from(shoo::Chip::Five); 1],
        }
    }

    fn insure(&self) -> Option<Bet> {
        if self.counter.count() >= 3.0 {
            return Some(Bet::from(shoo::Chip::Hundred));
        }

        None
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        self.inner.decide(hand, upcard)
    }

    fn process(&mut self, hands: &[Hand], dealer: &Hand, _outcomes: &[Outcome]) {
        for hand in hands {
            for card in hand.into_iter() {
                self.counter.insert(card);
            }
        }
        for card in dealer.into_iter() {
            self.counter.insert(card);
        }
    }

    fn shoe_shuffled(&mut self) {
        self.counter.clear();
    }
}

impl APStrategy {
    pub fn new(num_decks: usize) -> Self {
        Self {
            counter: HiLoCounter::new(num_decks),
            inner: PABasicStrategy::new(Vec::new()),
        }
    }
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

/// Pad all trials to the length of longest simulation.
fn pad_trials<T: Clone>(trials: &mut Vec<Vec<T>>) -> usize {
    let maxlen = trials
        .iter()
        .map(|t| t.len())
        .fold(0, |acc, len| acc.max(len));
    for trial in trials.iter_mut() {
        let last = trial.last().cloned().unwrap();
        while trial.len() < maxlen {
            trial.push(last.clone());
        }
    }
    maxlen
}

/// Write the results to a CSV
fn write_result_csv(
    file_name: &str,
    trials: Vec<Vec<Vec<usize>>>,
    iters: usize,
) -> std::io::Result<()> {
    let mut wtr = csv::Writer::from_path(file_name)?;

    // Headers: Iter, Trial 1, Trial 2, ...
    // Each value is the difference between strategy 1 and strategy 2
    let mut headers = vec!["Iter".to_string()];
    for i in 0..trials.len() {
        headers.push(format!("Trial {}", i + 1));
    }
    wtr.write_record(&headers)?;

    for i in 0..iters {
        let mut record = vec![i.to_string()];
        for trial in trials.iter() {
            let data: &Vec<usize> = &trial[i];
            assert_eq!(
                data.len(),
                2,
                "Each trial at time 't' should have two strategies"
            );
            let diff = data[1] as isize - data[0] as isize;
            record.push(diff.to_string());
        }
        wtr.write_record(&record)?;
    }

    wtr.flush()
}

fn main() -> std::io::Result<()> {
    let bankroll: Bet = Bet::from(100000);
    let num_decks = 2;
    let rules = Rules::pennsylvania(num_decks, 0.7, 4, 4);

    let mut trials = Vec::new();
    for _ in 0..20 {
        let mut sim = Simulator::new_boxed(Ploppy, bankroll.clone(), rules.clone());
        sim.insert_boxed(APStrategy::new(num_decks), bankroll.clone());

        let res = sim.simulate(100000);
        let final_bankroll = res.last().unwrap();

        eprintln!(
            "Final: AP {} - {} Ploppy",
            final_bankroll[1], final_bankroll[0]
        );

        trials.push(res);
    }

    let max_iters = pad_trials(&mut trials);

    write_result_csv("gambling_results.csv", trials, max_iters)?;

    Ok(())
}
