// WAP to return longest word from the sentence
fn main() {
    let text = "main.rs mein code likha hai ki! programming word answermedammit mein aana chahiye.";

    let longest_word = longest_word(&text);

    println!("longest word is: {longest_word}");
}

fn longest_word(text: &str) -> String {
    if text.trim().len() == 0 {
        return String::new()
    }

    let mut longest_word = String::new();
    let mut current_word = String::new();

    for c in text.chars() {
        if c.is_alphanumeric() {
            current_word.push(c);
        } else if c == ' ' || c.is_ascii_punctuation() {
            if current_word.len() > longest_word.len() {
                longest_word = current_word;
            }
            current_word = String::new();
        }
    }

    longest_word
}
