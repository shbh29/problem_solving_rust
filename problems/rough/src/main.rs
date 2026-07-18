
#[derive(Debug)]
struct A {
    b: usize,
    c: String,
}

fn main() {
    let a = A {b: 1, c: "abc".to_string() };

    // a.b = 2; This helped me build better understandhing that any member variable if modified in struct type then the struct object must be marked mutable. 
    println!("A: {:?}", a);
    
}
