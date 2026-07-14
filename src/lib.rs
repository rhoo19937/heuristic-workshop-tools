use std::fmt::Write;
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

pub const N: usize = 8;
pub const PERIOD: usize = 1000;

#[derive(Clone, Debug)]
pub struct Event {
    pub demand: i32,
    pub time: i32,
    /// このターンに交換・売却した各タンクに割り当てる次の容量。
    pub replacement_capacity: [i32; N],
}

#[derive(Clone, Debug)]
pub struct Input {
    pub initial_demand: i32,
    pub initial_time: i32,
    pub initial_capacity: [i32; N],
    pub events: Vec<Event>,
}

pub fn gen(seed: u64) -> Input {
    let mut rng = StdRng::seed_from_u64(seed);
    let initial_demand = rng.gen_range(1..=50);
    let initial_time = rng.gen_range(1..=10);
    let mut initial_capacity = [0; N];
    for c in &mut initial_capacity {
        *c = rng.gen_range(1..=10);
    }
    let mut events = Vec::with_capacity(PERIOD);
    for _ in 0..PERIOD {
        let demand = rng.gen_range(1..=50);
        let time = rng.gen_range(1..=10);
        let mut replacement_capacity = [0; N];
        for c in &mut replacement_capacity {
            *c = rng.gen_range(1..=10);
        }
        events.push(Event { demand, time, replacement_capacity });
    }
    Input { initial_demand, initial_time, initial_capacity, events }
}

impl std::fmt::Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} {}", N, PERIOD)?;
        writeln!(f, "{} {}", self.initial_demand, self.initial_time)?;
        writeln!(f, "{}", self.initial_capacity.iter().map(i32::to_string).collect::<Vec<_>>().join(" "))?;
        for event in &self.events {
            writeln!(f, "{} {} {}", event.demand, event.time, event.replacement_capacity.iter().map(i32::to_string).collect::<Vec<_>>().join(" "))?;
        }
        Ok(())
    }
}

pub fn parse_input(s: &str) -> Result<Input, String> {
    let mut it = s.split_whitespace();
    let parse = |it: &mut std::str::SplitWhitespace<'_>| -> Result<i32, String> {
        it.next().ok_or_else(|| "Unexpected EOF".to_owned())?.parse().map_err(|_| "Parse error".to_owned())
    };
    let n = parse(&mut it)? as usize;
    let period = parse(&mut it)? as usize;
    if n != N || period != PERIOD { return Err(format!("Expected N={} and PERIOD={}", N, PERIOD)); }
    let initial_demand = parse(&mut it)?;
    let initial_time = parse(&mut it)?;
    let mut initial_capacity = [0; N];
    for x in &mut initial_capacity { *x = parse(&mut it)?; }
    let mut events = Vec::with_capacity(PERIOD);
    for _ in 0..PERIOD {
        let demand = parse(&mut it)?;
        let time = parse(&mut it)?;
        let mut replacement_capacity = [0; N];
        for x in &mut replacement_capacity { *x = parse(&mut it)?; }
        events.push(Event { demand, time, replacement_capacity });
    }
    if it.next().is_some() { return Err("Too many tokens in input".to_owned()); }
    Ok(Input { initial_demand, initial_time, initial_capacity, events })
}

#[derive(Clone, Debug)]
pub struct State {
    pub capacity: [i32; N],
    pub amount: [i32; N],
    pub demand: i32,
    pub time: i32,
    pub score: i64,
}

impl State {
    pub fn new(input: &Input) -> Self {
        Self { capacity: input.initial_capacity, amount: [0; N], demand: input.initial_demand, time: input.initial_time, score: 0 }
    }

    pub fn query(&self) -> String {
        let mut s = format!("{} {}\n", self.demand, self.time);
        writeln!(s, "{}", self.capacity.iter().map(i32::to_string).collect::<Vec<_>>().join(" ")).unwrap();
        writeln!(s, "{}", self.amount.iter().map(i32::to_string).collect::<Vec<_>>().join(" ")).unwrap();
        s
    }

    fn meet_new_customer(&mut self, event: &Event) {
        self.demand = event.demand;
        self.time = event.time;
    }

    fn advance(&mut self, event: &Event) {
        self.time -= 1;
        if self.time <= 0 { self.meet_new_customer(event); }
    }

    pub fn apply(&mut self, line: &str, event: &Event) -> Result<(), String> {
        let mut tokens = line.split_whitespace();
        let command = tokens.next().ok_or_else(|| "Unexpected EOF".to_owned())?;
        let index = |token: Option<&str>| -> Result<usize, String> {
            let x: usize = token.ok_or_else(|| "Missing tank index".to_owned())?.parse().map_err(|_| "Tank index must be an integer".to_owned())?;
            if !(1..=N).contains(&x) { return Err(format!("Tank index out of range: {}", x)); }
            Ok(x - 1)
        };
        match command {
            "fill" => {
                let i = index(tokens.next())?;
                if tokens.next().is_some() { return Err("Too many tokens for fill".to_owned()); }
                self.amount[i] = self.capacity[i];
                self.advance(event);
            }
            "move" => {
                let from = index(tokens.next())?;
                let to = index(tokens.next())?;
                if tokens.next().is_some() { return Err("Too many tokens for move".to_owned()); }
                if from == to { return Err("MOVE: same tank is specified as from and to.".to_owned()); }
                let moved = self.amount[from].min(self.capacity[to] - self.amount[to]);
                self.amount[from] -= moved;
                self.amount[to] += moved;
                self.advance(event);
            }
            "change" => {
                let i = index(tokens.next())?;
                if tokens.next().is_some() { return Err("Too many tokens for change".to_owned()); }
                self.amount[i] = 0;
                self.capacity[i] = event.replacement_capacity[i];
                self.advance(event);
            }
            "pass" => {
                if tokens.next().is_some() { return Err("Too many tokens for pass".to_owned()); }
                self.time = 0;
                self.advance(event);
            }
            "sell" => {
                let n: usize = tokens.next().ok_or_else(|| "Missing number of tanks".to_owned())?.parse().map_err(|_| "Number of tanks must be an integer".to_owned())?;
                if !(1..=N).contains(&n) { return Err(format!("SELL: number of tanks {} is invalid.", n)); }
                let mut used = [false; N];
                let mut indices = Vec::with_capacity(n);
                let mut sum = 0;
                for _ in 0..n {
                    let i = index(tokens.next())?;
                    if used[i] { return Err(format!("SELL: tank {} is used more than once.", i + 1)); }
                    if self.amount[i] == 0 { return Err("SELL: empty tank is used.".to_owned()); }
                    used[i] = true;
                    sum += self.amount[i];
                    indices.push(i);
                }
                if tokens.next().is_some() { return Err("Too many tokens for sell".to_owned()); }
                if sum != self.demand { return Err(format!("SELL: sum of the specified tanks {} does not equal D {}.", sum, self.demand)); }
                self.score += (self.demand as i64).pow(2);
                for i in indices {
                    self.amount[i] = 0;
                    self.capacity[i] = event.replacement_capacity[i];
                }
                self.time = 0;
                self.advance(event);
            }
            _ => return Err(format!("Unknown command: {}", command)),
        }
        Ok(())
    }
}
