use rand::prelude::*;
use std::io::{self, Write};

const W1: &str = include_str!("../words/1k.txt");
const W2: &str = include_str!("../words/5k.txt");
const W3: &str = include_str!("../words/8k.txt");
const W4: &str = include_str!("../words/10k.txt");
const W5: &str = include_str!("../words/13k.txt");
const DEFALUT_WORD: &str = "CARGO";
const context1: &str = "1k  words (0)\n5k  words (1)\n8k  words (2)\n10k words (3)\n13k words (4)\n";

fn print_n_flush(print_value: &String) {
    print!("{}", print_value);
    io::stdout().flush().expect("Flush failed");
}

fn input(inp: &mut String) {
    io::stdin().read_line(inp).expect("Error");
}

fn input_with_context(print_value: &String, inp: &mut String) {
    print_n_flush(print_value);
    input(inp)
}

fn main() {
    let default_words: Vec<&str> = W1.split(", ").collect();
    let mut rng = rand::rng();
    let mut user_input: i32;
    

    let matrice_words: Vec<Vec<&str>> = vec![
        default_words.clone(), 
        W2.split(", ").collect(), 
        W3.split(", ").collect(), 
        W4.split(", ").collect(), 
        W5.split(", ").collect()
    ];

    let choice_list:Vec <&str> = loop {
        let mut user_input_original = String::new();
        input_with_context(&String::from(context1), &mut user_input_original);
        if user_input_original.trim().is_empty() || user_input_original.trim().parse().unwrap_or(f32::NAN).is_nan() {
            continue;
        }
        
        user_input = user_input_original.trim().parse().expect("You're not supposed to see this");
        if (0..=4).contains(&user_input) {
            break matrice_words.get(0).clone().unwrap_or(&default_words).to_vec();
        }
        
    };



    // let choice = *list_of_words1.choose(&mut rng).unwrap_or(&DEFALUT_WORD);
    // println!("choice : {}", choice);
}
