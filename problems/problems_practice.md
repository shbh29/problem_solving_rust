Problem 1 (Warm-up): Longest String

Difficulty: ⭐☆☆☆☆

Write:

fn longest(a: &str, b: &str) -> &str

Return the longer string.

Example:

assert_eq!(longest("cat", "elephant"), "elephant");

Concepts

&str
Lifetime annotations
Borrowing
Problem 2: Word Counter

Given:

let text = "Rust is fast and Rust is safe";

Write:

fn count_words(text: &str) -> usize

Expected:

6

Use:

split_whitespace()

Concepts

&str
Borrowing
Iterators (basic)
Problem 3: Find Longest Word

Write:

fn longest_word(sentence: &str) -> Option<&str>

Example:

longest_word("Rust makes systems programming fun")

returns

Some("programming")

If:

""

Return:

None

Concepts

Option
&str
Lifetimes
Problem 4: Parse Numbers

Input:

"10,20,30,40"

Write:

fn sum(text: &str) -> Result<i32, std::num::ParseIntError>

Output:

Ok(100)

Input:

"10,20,abc,40"

Output:

Err(...)

Use:

?

This is excellent practice for Result.

Problem 5: User Lookup

Create:

struct User {
    id: u32,
    name: String,
}

Store:

Alice
Bob
Charlie

Write:

fn find_user(users: &[User], id: u32) -> Option<&User>

Return:

Some(user)

or


None

Concepts

Borrowing
Slices
Option
Problem 6: Simple Bank Account
struct BankAccount {
    owner: String,
    balance: i32,
}

Implement:

deposit(...)
withdraw(...)

withdraw() should return

Result<(), String>

If insufficient funds:

Err("Insufficient funds")

Otherwise:

Ok(())

Concepts

&mut self
Result
Ownership
Problem 7: Trait Practice

Create:

trait Shape {
    fn area(&self) -> f64;
}

Implement it for

Circle
Rectangle
Square

Then write:

fn print_area(shape: &impl Shape)

Concepts

Traits
&self
Dynamic behavior through traits
Problem 8 (Excellent Practice): Mini Library

Create:

struct Book {
    id: u32,
    title: String,
    available: bool,
}

Implement:

borrow_book(...)

Returns

Result<(), String>

Rules:

Book not found → Err
Already borrowed → Err
Otherwise mark unavailable and return Ok

Also implement:

find_book(...)

Returns:

Option<&Book>

This combines:

Ownership
Mutable borrowing
Immutable borrowing
Option
Result
Problem 9 (Most Valuable)

Implement a tiny Student Database.

struct Student {
    id: u32,
    name: String,
    marks: u32,
}

Write:

add_student(...)
find_student(...)
update_marks(...)
topper(...)

Use:

Option
Result
&str
String
&mut
Borrowing

No cloning unless absolutely necessary.

This is surprisingly close to real backend CRUD logic.

Problem 10 (Challenge)

Implement your own Option.

enum MyOption<T> {
    Some(T),
    None,
}

Implement:

is_some()
is_none()
unwrap()
unwrap_or()

This will make you appreciate how elegant Rust's standard library is.

The one I recommend you solve first

Given your background (Java backend, moving toward Rust backend/security), I recommend Problem 8: Mini Library.

It naturally exercises almost every concept you've learned:

struct Book {
    id: u32,
    title: String,
    available: bool,
}

Implement these methods:

add_book(...)
find_book(...)
borrow_book(...)
return_book(...)
list_available(...)

Rules:

No unnecessary cloning of String.
Use &str for function parameters whenever ownership isn't needed.
Return Option when something may not exist.
Return Result when an operation can fail.
Use &self for read-only methods and &mut self for methods that modify the library.

This mirrors the kind of CRUD-style service logic you'll build in backend applications, while reinforcing Rust's ownership and borrowing model. Once you're comfortable with this, you'll be well prepared to move on to collections, iterators, and error handling patterns used in real Rust services.