use rand::prelude::*;
use std::io::{self, Write};

const W1: &str = include_str!("../words/1k.txt");
const W2: &str = include_str!("../words/5k.txt");
const W3: &str = include_str!("../words/8k.txt");
const W4: &str = include_str!("../words/10k.txt");
const W5: &str = include_str!("../words/13k.txt");
const DEFALUT_WORD: &str = "CARGO";
const DEFAULT_LIST_OF_WORD: [&'static str; 1] = ["CARGO"];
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

fn get_choice_number_of_words<'matrice>(matrice: &'matrice Vec<Vec<&str>>) -> Vec<&'matrice str>{
    let mut user_input: usize;

    return loop {
        let mut user_input_original = String::new();
        input_with_context(&String::from(context1), &mut user_input_original);
        
        match user_input_original.trim().parse() {
            Ok(n) => user_input = n,
            Err(_) => continue
        }
        
        if let Some(list) = matrice.get(user_input) {
            println!("user input : {}", user_input);
            break list.to_vec();
        }
    }
}

fn main() {
    let mut rng = rand::rng();    

    let matrice_words: Vec<Vec<&str>> = vec![
        W1.split(", ").collect(), 
        W2.split(", ").collect(), 
        W3.split(", ").collect(), 
        W4.split(", ").collect(), 
        W5.split(", ").collect()
    ];

    let value = get_choice_number_of_words(&matrice_words);
    
}
