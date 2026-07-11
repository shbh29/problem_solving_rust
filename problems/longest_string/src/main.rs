fn main() {
    println!("Hello, world!");
    println!("longest: {}", longest("ade", "bc"));
}

fn longest<'a>(a : &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() {
        return a;
    }
    return b;
}