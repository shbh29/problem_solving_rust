
fn main() {
    let text = "Rust is fast and Rust is safe";

    let word_count = count_words(&text);

    println!("Word count is: {word_count}");
}

fn count_words(sentence: &str) -> usize {
    if sentence.trim().len() == 0 {
        return 0;
    }

    let mut counter = 1;

    for c in sentence.chars() {
        if c == ' ' {
            counter += 1;
        }
    }
    
    return counter;
}