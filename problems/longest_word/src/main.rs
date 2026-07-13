// WAP to return longest word from the sentence
fn main() {
    let text = "main.rs mein code likha hai ki! programming word answermedammit mein aana chahiye.";

    match longest_word(&text) {
        Some(word) => println!("longest word is: {word}"),
        None => println!("no words found"),
    }
}

fn longest_word(text: &str) -> Option<String> {
    let mut longest = String::new();
    let mut current = String::new();

    for c in text.chars() {
        if c.is_alphanumeric() {
            current.push(c);
        } else {
            if current.len() > longest.len() {
                longest = current;
            }
            current = String::new();
        }
    }

    // flush the last word (in case the string doesn't end with a delimiter)
    if current.len() > longest.len() {
        longest = current;
    }

    if longest.is_empty() { None } else { Some(longest) }
}
