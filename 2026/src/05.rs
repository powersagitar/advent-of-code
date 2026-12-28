use regex::Regex;
use std::{
    collections::{HashSet, VecDeque},
    io::{self, Read},
};

#[derive(Debug)]
enum Button {
    App(i32),
    Mul(i32),
    Div(i32),
    Rep(i32, i32),
    Oct,
    Bksp,
}

fn parse_tokens(tokens: Vec<String>) -> Vec<Button> {
    let re_app = Regex::new(r"^\[([0-9]+)\]$").unwrap();
    let re_mul = Regex::new(r"^\[\*([0-9]+)\]$").unwrap();
    let re_div = Regex::new(r"^\[\/([0-9]+)\]$").unwrap();
    let re_rep = Regex::new(r"^\[([0-9]+)->([0-9]+)\]$").unwrap();
    let re_oct = Regex::new(r"^\[oct\]$").unwrap();
    let re_bksp = Regex::new(r"^\[bksp\]$").unwrap();

    let mut buttons: Vec<Button> = Vec::new();

    for token in tokens {
        if let Some(caps) = re_app.captures(&token) {
            let (_, [x]) = caps.extract();
            let x = x.parse().unwrap();
            buttons.push(Button::App(x));
        } else if let Some(caps) = re_mul.captures(&token) {
            let (_, [x]) = caps.extract();
            let x = x.parse().unwrap();
            buttons.push(Button::Mul(x));
        } else if let Some(caps) = re_div.captures(&token) {
            let (_, [x]) = caps.extract();
            let x = x.parse().unwrap();
            buttons.push(Button::Div(x));
        } else if let Some(caps) = re_rep.captures(&token) {
            let (_, [a, b]) = caps.extract();
            let [a, b] = [a.parse().unwrap(), b.parse().unwrap()];
            buttons.push(Button::Rep(a, b));
        } else if re_oct.find(&token).is_some() {
            buttons.push(Button::Oct);
        } else if re_bksp.find(&token).is_some() {
            buttons.push(Button::Bksp);
        } else {
            unreachable!();
        }
    }

    buttons
}

fn simulate(val: i32, button: &Button) -> Option<i32> {
    let wb_buf = match button {
        Button::App(x) => {
            if val == 0 {
                *x
            } else {
                let mut str = val.to_string();
                str.push_str(x.to_string().as_str());
                str.parse().unwrap()
            }
        }
        Button::Mul(x) => val * x,
        Button::Div(x) => val / x,
        Button::Rep(a, b) => {
            let str = val.to_string().replace(&a.to_string(), &b.to_string());
            str.parse().unwrap()
        }
        Button::Oct => format!("{val:o}").parse::<i32>().unwrap(),
        Button::Bksp => val / 10,
    };

    if wb_buf < 10000 { Some(wb_buf) } else { None }
}

fn main() {
    let tokens: Vec<String> = {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).unwrap();
        buf.split(" ").map(|str| str.to_string()).collect()
    };

    let buttons = parse_tokens(tokens);

    let mut queue = VecDeque::<i32>::from(vec![0]);
    let mut reachable_numbers = HashSet::<i32>::new();
    let mut memo = HashSet::<i32>::new();

    while let Some(number) = queue.pop_front() {
        if memo.contains(&number) {
            continue;
        } else {
            memo.insert(number);
        }

        for button in buttons.iter() {
            let new_val = simulate(number, button);
            if let Some(x) = new_val {
                queue.push_back(x);
                reachable_numbers.insert(x);
            }
        }
    }

    let reachable_sum = reachable_numbers.iter().sum::<i32>();

    println!("sum of all reachable numbers: {reachable_sum}");
}
