use std::io;
use std::fs;

fn main() {
    let word = user_answer_taking();
    let token_size = calculate_token(word);
    println!("You word's token size is {}", token_size);

    
}

fn user_answer_taking() -> String {
    println!("Hello, write your word or give me the path of your .txt document!");
    let mut user_answer = String::new();
    io::stdin()
        .read_line(&mut user_answer)
        .expect("Write the fucking good text");
    let trimed_answer = user_answer.trim().trim_matches('"').to_string();
    if user_answer.contains('\\') || user_answer.contains('/')  {
        let contents = fs::read_to_string(trimed_answer).expect("Should have been able to read the file");
        contents
    }else {
        trimed_answer
    }
    
}

fn calculate_token(word:String) -> usize {
    let token_calculation: usize;
    let char_size = word.chars().count();
    if char_size == 0 { return 0; }
    if char_size >= 4 {
        token_calculation = char_size/4;
        
    }else{
        token_calculation = 1;
    }
    
    token_calculation
}


