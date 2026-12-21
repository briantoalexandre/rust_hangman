use rand::prelude::*;
use std::io::{self, Write};

const W1: &str = include_str!("../words/1k.txt");
const W2: &str = include_str!("../words/5k.txt");
const W3: &str = include_str!("../words/8k.txt");
const W4: &str = include_str!("../words/10k.txt");
const W5: &str = include_str!("../words/13k.txt");
const DEFALUT_WORD: &str = "CARGO";
const CONTEXT1: &str = "1k  words (0)\n5k  words (1)\n8k  words (2)\n10k words (3)\n13k words (4)\n\n:";
const CONTEXT2: &str = "Guess a letter\n\n:";
const SPACING: &str =  "\n\n\n\n\n\n\n\n";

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

fn get_choice_number_of_words(matrice: Vec<Vec<&str>>) -> Vec<&str>{
    let mut user_input: usize;
    let context = format!("{}{}", SPACING, CONTEXT1);

    return loop {
        let mut user_input_original = String::new();

        input_with_context(&String::from(context.as_str()), &mut user_input_original);
        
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

fn start_game(list: Vec<&str>) {
    let mut rng = rand::rng();    
    let mut chance: i32 = 0;
    let mut found_letters: Vec<char> = Vec::new();

    let chosen_word: &str = *list.choose(&mut rng).unwrap_or(&DEFALUT_WORD);
    let mut hidden_word: String = "_ ".repeat(chosen_word.len()*2)[..chosen_word.len()*2 - 1].to_string();

    print_n_flush(&format!("{}The word was {}\nYou won in {} tries", SPACING, chosen_word, loop {
        let mut user_input_original = String::new();
        //let hidden_word = current_state_of_word.get(current_state_of_word.len() - 1).unwrap();
        let concat = format!("{}tries : {}\n{}\n{}", SPACING, chance, hidden_word, CONTEXT2);
        input_with_context(&String::from(concat), &mut user_input_original);
        
        if user_input_original.trim().len() == 1 && ("A"..="Z").contains(&user_input_original.to_uppercase().trim()){
            let char_input = user_input_original.to_uppercase().trim().chars().next().unwrap();
            if found_letters.contains(&char_input) {
                continue
            }
            found_letters.push(char_input);
            let indices: Vec<usize> = chosen_word.match_indices(char_input).map(|(x,_)| x*2).collect();
            if indices.is_empty() {
                chance += 1;
                continue
            }
            let mut temp_characters: Vec<char> = hidden_word.chars().collect();
            
            for i in indices {
                temp_characters[i] = char_input;
            }
            hidden_word = temp_characters.into_iter().collect::<String>();
            
            if &hidden_word.replace(" ", "") == &chosen_word {
                
                break chance
                
            }
        }
        
    }).to_string());
}

fn main() {
    

    let matrice_words: Vec<Vec<&str>> = vec![
        W1.split(", ").collect(), 
        W2.split(", ").collect(), 
        W3.split(", ").collect(), 
        W4.split(", ").collect(), 
        W5.split(", ").collect()
    ];

    let difficulty: Vec<&str> = get_choice_number_of_words(matrice_words);
    start_game(difficulty);



    
    
}
