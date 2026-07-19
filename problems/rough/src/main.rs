use std::cmp::Reverse;
#[derive(Debug)]
struct a {
    v: usize,
}

fn main() {
    let a = a {v:5};
    println!("Reverse: {:?}", std::cmp::Reverse(&a));

    println!("value: {:?}", a);
    // This program helped me understand the relation between borrowing an immutable reference and using the Clone method.

    let mut bh = std::collections::BinaryHeap::new();
    bh.push(Reverse(2));
    bh.push(Reverse(5));
    bh.push(Reverse(1));

    for i in 1..4 {
        println!("Peek {i}: {:?}", bh.pop());
    }
}