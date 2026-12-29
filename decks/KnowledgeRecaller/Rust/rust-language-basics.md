# Rust — Language Basics and Practice

## Variables, Constants, and Primitive Types

### Variable Bindings and Mutability

#### Problem Statement

The following snippet is meant to print `bye` and `hello`, then a length. Three lines are missing.

```rust
pub fn mutating_variables() -> String {
    // 1. Declare a mutable variable `text` with value "hello"
    // 2. Call `mutates_value` with a mutable reference to `text`
    // 3. Return `text`
}

// Do not change this function
pub fn mutates_value(value: &mut String) {
    *value = String::from("bye");
}
```

> **Question #1: Declare a mutable variable**
>
> Replace the first comment with the declaration of `text`. Choose the correct `let` form and the correct way to build an owned `String`.

> **Answer #1: Declare a mutable variable**
>
> ```rust
> let mut text = String::from("hello");
> ```
>
> - `let mut` makes the binding mutable; without `mut` the later `&mut text` would be rejected with E0596.
> - `String::from("hello")` allocates an owned, growable string on the heap.
> - The type is inferred as `String` from the constructor, so no annotation is needed.

> **Question #2: Pass a mutable reference**
>
> Fill in the call to `mutates_value` so the function can replace the contents of `text`.

> **Answer #2: Pass a mutable reference**
>
> ```rust
> mutates_value(&mut text);
> ```
>
> `&mut text` creates a mutable borrow. Only one mutable borrow of `text` may be alive at a time, and there must be no immutable borrow alive simultaneously. Because the call ends before `text` is returned, the borrow is released immediately and `text` can be used again.

> **Question #3: Return the value**
>
> Complete the function body so it returns the mutated `String`.

> **Answer #3: Return the value**
>
> ```rust
> text
> ```
>
> or, equivalently, `return text;`. The return type is `String`, and `text` is an owned `String` that is moved out of the function. Writing `text` as the last expression (no semicolon) is the idiomatic form.

### Constants

#### Problem Statement

The challenge asks for a constant `MAX_SIZE` equal to `100`, defined **outside** `main`.

> **Question #1: Declare a module-level constant**
>
> Fill in the line that defines the constant.

> **Answer #1: Declare a module-level constant**
>
> ```rust
> pub const MAX_SIZE: i32 = 100;
> ```
>
> - `const` items must be annotated with a type; `const MAX_SIZE = 100;` does not compile.
> - Constant names use `SCREAMING_SNAKE_CASE`.
> - Constants are inlined at compile time and have no fixed address, unlike `static`.
> - `pub` exposes it to other modules, which is required for the challenge harness.

### Primitive Types and Tuples

#### Problem Statement

```rust
pub fn data_types() -> (u8, f64, bool, char) {
    // 1. `u8` with value 42
    // 2. `f64` with value 3.14
    // 3. `bool` with value false
    // 4. `char` with value 'a'
    // 5. Return the tuple in that order
}
```

> **Question #1: Declare one value per primitive type**
>
> Write the four bindings with explicit type annotations.

> **Answer #1: Declare one value per primitive type**
>
> ```rust
> let u8_data: u8 = 42;
> let f64_data: f64 = 3.14;
> let bool_data: bool = false;
> let char_data: char = 'a';
> ```
>
> - `u8` covers `0..=255`; `42` fits without a suffix.
> - `f64` is the default float type; `3.14` already infers to it.
> - `bool` holds only `true` / `false`.
> - `char` is a single Unicode scalar value written with **single** quotes; `"a"` is a `&str`, not a `char`.

> **Question #2: Return the tuple**
>
> Fill in the final expression.

> **Answer #2: Return the tuple**
>
> ```rust
> (u8_data, f64_data, bool_data, char_data)
> ```
>
> The tuple pattern in the return type `(u8, f64, bool, char)` must match the tuple value position by position. The last line has no semicolon, so its value becomes the function result.

### Type Conversion with `as`

#### Problem Statement

`slice.len()` returns `usize`, whose width depends on the target architecture (64 bits on a 64-bit machine), while the challenge returns `u32`.

```rust
pub fn count_characters(s: &str) -> u32 {
    // Count the number of characters in the string
}
```

> **Question #1: Count characters and cast the result**
>
> Implement the function so it returns the number of Unicode characters, not the number of bytes.

> **Answer #1: Count characters and cast the result**
>
> ```rust
> s.chars().count() as u32
> ```
>
> - `.chars()` iterates Unicode scalar values; `.bytes()` would count UTF-8 bytes, and `.len()` returns a byte length.
> - `.count()` returns `usize`, so `as u32` converts it. Without the cast the function would not type-check against `-> u32`.
> - `as` is a lossy, unchecked numeric conversion: it truncates on overflow instead of returning a `Result`.

### Mixed-Precision Arithmetic

#### Problem Statement

Given `let n = 5usize;` and `let mean: f64`, the expression below is meant to compute `sum / 2.0`:

```rust
sum / n as f64
```

> **Question #1: Why is `sum / n as f64` invalid, and how do you fix it?**
>
> Assume `sum: f64`.

> **Answer #1: Why is `sum / n as f64` invalid, and how do you fix it?**
>
> `as` binds tighter than `/`, so the expression already parses as `sum / (n as f64)` and is actually valid. The real trap is the opposite cast:
>
> ```rust
> // WRONG: integer division truncates, then converts
> (sum / n) as f64
>
> // RIGHT: convert first, then divide in floating point
> sum / n as f64
> ```
>
> Rust has no implicit numeric promotion like C. Every mixed-type operation on `f64` / `usize` / `i32` needs an explicit `as` cast, and the *placement* of the cast decides whether the division is integer or floating point.

## Ownership and Borrowing

### Ownership Rules

#### Problem Statement

Four rules govern ownership in Rust:

1. Each value has a single owner variable.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value is dropped.
4. You can have either one mutable reference **or** any number of immutable references, but never both at once.

The snippet below is intended to compile but fails:

```rust
pub fn calculate_and_modify() -> (String, usize) {
    let mut s = String::from("hello");
    let length = s.len();

    let s2 = &s;               // (1) immutable borrow
    s.push_str(", world");     // (2) mutable borrow
    println!("{}", s2);        // (3) immutable borrow used here

    (s, length)
}
```

> **Question #1: Name the error and the rule that is broken**
>
> What error does the compiler emit, which rule does it violate, and why does the later `println!` matter?

> **Answer #1: Name the error and the rule that is broken**
>
> ```
> error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
>  --> src/lib.rs:6:5
>   |
> 5 |     let s2 = &s;
>   |              -- immutable borrow occurs here
> 6 |     s.push_str(", world");
>   |     ^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
> 7 |
> 8 |     println!("{}", s2);
>   |                    -- immutable borrow later used here
> ```
>
> - Rule 4 is broken: `s2` is a live immutable borrow and `push_str` needs `&mut s`.
> - The borrow checker uses **non-lexical lifetimes**: the immutable borrow lives from `let s2 = &s` until its *last use*, here the `println!`. Removing that `println!` would make the code compile.
> - This is what prevents data races at compile time.

> **Question #2: Fix the borrow conflict**
>
> Reorder or restructure the code so the intended output is `hello, world`.

> **Answer #2: Fix the borrow conflict**
>
> ```rust
> s.push_str(", world");
> let s2 = &s;
> println!("{}", s2);
> ```
>
> The mutable borrow now finishes before the immutable borrow starts, so the two do not overlap. Reborrowing is allowed again once the `&mut`'s last use has passed.
>
> In C++ the equivalent compiles silently (`const std::string& s2 = s; s.append(", world");`) and a `const char*` version can even dangle into undefined behaviour. Rust rejects both at compile time.

### References and Borrowing

#### Problem Statement

```rust
fn main() {
    let s1 = String::from("hello");
    // borrow s1, print s1 and its length afterwards
}

// s is an immutable reference to a String
fn calculate_length(s: &String) -> usize {
    s.len()
}
```

> **Question #1: Call `calculate_length` without moving `s1`**
>
> Fill in the missing line inside `main`.

> **Answer #1: Call `calculate_length` without moving `s1`**
>
> ```rust
> let len = calculate_length(&s1);
> println!("The length of '{}' is {}.", s1, len);
> ```
>
> `&s1` creates an immutable reference, so `calculate_length` borrows the string instead of taking ownership. If you passed `s1` by value, it would be moved and `println!("{}", s1)` would fail with E0382 (use of moved value).

> **Question #2: Append a suffix in place**
>
> Complete the function so it appends `suffix` to `s`.

> **Answer #2: Append a suffix in place**
>
> ```rust
> pub fn append_suffix(s: &mut String, suffix: &str) {
>     s.push_str(suffix);
> }
> ```
>
> - `&mut String` accepts `&mut s` at the call site and avoids allocating.
> - `suffix: &str` accepts both `&String` (via deref coercion) and `&String::from(suffix)`.
> - Prefer `&str` over `&String` for read-only parameters: `&String` forces every caller to hold a `String`, while `&str` also takes literals and slices.

### Vectors, Indexing, and `get`

#### Problem Statement

```rust
fn main() {
    let v: Vec<i32> = vec![8, 16, 32, 64];
    // read index 2 and compute its base-2 logarithm
}
```

> **Question #1: Read element 2 safely and log2 it**
>
> Fill in the expression that yields a `u32` without panicking.

> **Answer #1: Read element 2 safely and log2 it**
>
> ```rust
> let get_ex: u32 = v.get(2).map(|q| q.ilog2()).unwrap();
> ```
>
> - `v[2]` panics on out-of-range; `v.get(2)` returns `Option<&i32>`.
> - `.map(|q| q.ilog2())` transforms `Some(&32)` into `Some(5)` without unwrapping, and `None` stays `None`.
> - `unwrap()` converts `Option<u32>` back into `u32`, panicking on `None`. In library code prefer `unwrap_or`, `?`, or an explicit `match`.

> **Question #2: Mutate each element through an iterator**
>
> Fill in the loop that adds `10` to every element of `values`.

> **Answer #2: Mutate each element through an iterator**
>
> ```rust
> let mut values = vec![10, 20, 30, 40, 50];
> for value in values.iter_mut() {
>     *value += 10;
> }
> println!("The modified vector is {:?}", values); // [20, 30, 40, 50, 60]
> ```
>
> `iter_mut()` yields `&mut i32`, so the dereference `*value` is required to write through the reference. `for value in values` would move the vector and `for value in &values` would only give you `&i32`.

> **Question #3: Double only the first three elements**
>
> Write the loop that multiplies `values[0..3]` by 2 through a mutable slice.

> **Answer #3: Double only the first three elements**
>
> ```rust
> for value in &mut values[0..3] {
>     *value *= 2;
> }
> ```
>
> `&mut values[0..3]` produces `&mut [i32]`; iterating it yields `&mut i32`. Slicing does not carry a step size, so to step through a slice use `values[0..3].iter().step_by(2)` for an immutable view.

## Control Flow and Loops

### if / else if / else

#### Problem Statement

```rust
pub fn check_number_sign(number: i32) -> String {
    // return "positive", "negative", or "zero"
}
```

> **Question #1: Classify a number with `if` / `else if` / `else`**
>
> Fill in the body.

> **Answer #1: Classify a number with `if` / `else if` / `else`**
>
> ```rust
> if number > 0 {
>     return String::from("positive");
> } else if number < 0 {
>     return String::from("negative");
> } else {
>     return String::from("zero");
> }
> ```
>
> - Rust conditions need no parentheses, and `if (x)` triggers a `unused_parens` warning.
> - Each branch returns early, so no trailing expression is needed.
> - An idiomatic alternative treats `if` as an expression and returns it directly:
>   ```rust
>   if number > 0 { "positive" } else if number < 0 { "negative" } else { "zero" }.to_string()
>   ```

### Ranges and Inclusive Ranges

#### Problem Statement

Sum the even numbers between `start` and `end`.

```rust
let mut sum = 0;
// loop from start to end, inclusive
```

> **Question #1: Use an inclusive range**
>
> Fill in the `for` header so that `end` is included, then add only even values.

> **Answer #1: Use an inclusive range**
>
> ```rust
> for i in start..=end {
>     if i % 2 == 0 {
>         sum += i;
>     }
> }
> ```
>
> - `start..end` is half-open (`end - 1` is the last value); `start..=end` includes `end`. Getting this wrong is the classic off-by-one in Rust.
> - `sum` must be declared `let mut sum = 0;`, and its type is inferred from `i` (e.g. `i32`).
> - `break` and `continue` work as in C, but `continue 'outer` with a label is also available for nested loops.

### `for` Loop vs `map`

#### Problem Statement

You want to join `parts` with a separator into one `String`. Compare the two styles:

```rust
// A — loop
let mut s = String::new();
for item in &parts { /* ... */ }

// B — iterator
parts.iter().map(|item| write!(s, "{}{} ", item, sep));
```

| | `for` loop | `iter().map(...)` |
|---|---|---|
| Purpose | perform side effects / iterate | *transform* each element into a new value |
| Returns | `()` | a lazy iterator of transformed values |
| Runs when? | immediately | only when consumed (`.collect()`, `.for_each()`, …) |
| Mutating a captured variable | easy | awkward / usually wrong |

> **Question #1: Why does variant B write nothing?**
>
> `write!(s, ...)` inside `.map(...)` looks correct, yet `s` stays empty and the compiler warns about an unused `Map`. Explain all the reasons.

> **Answer #1: Why does variant B write nothing?**
>
> 1. **`map` is lazy.** It only builds a `Map` iterator; nothing runs until a consumer (`.collect()`, `.for_each()`, `.sum()`) drives it. The line creates the iterator and immediately drops it, producing `warning: unused Map that must be used`.
> 2. **`map` is not for side effects.** Its signature is `FnMut(Self::Item) -> B` — value in, value out. Writing into `s` is a side effect, the opposite of its contract.
> 3. **`write!` returns a `Result`.** So the iterator would yield `Result`s, not perform meaningful writes.
> 4. **Borrows.** The closure would need to hold `&mut s` across lazy calls, which cannot be done cleanly — and it is never forced to run anyway.

> **Question #2: Fix the code with a loop, then with `for_each`**
>
> Write both idiomatic versions that append `item` followed by `sep`.

> **Answer #2: Fix the code with a loop, then with `for_each`**
>
> ```rust
> // Loop: clearest for accumulating into a String
> let mut s = String::new();
> for item in &parts {
>     s.push_str(item);
>     s.push_str(sep);
> }
> ```
>
> ```rust
> // Iterator style with the method meant for side effects
> let mut s = String::new();
> parts.iter().for_each(|item| {
>     s.push_str(item);
>     s.push_str(sep);
> });
> ```
>
> `for_each` is eager and its closure returns `()`. Mental model: `for x in items { … }` turns on the stove now; `items.iter().map(|x| …)` only writes the recipe card. Use `for` or `for_each` for side effects and `map` for building a **new** collection.

## Iterators and Closures

### Filtering and Mapping

#### Problem Statement

```rust
let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
// collect the odd numbers into a Vec<i32>
```

> **Question #1: Filter odd values**
>
> Fill in the iterator chain that produces `[1, 3, 5, 7, 9]`.

> **Answer #1: Filter odd values**
>
> ```rust
> let odd_numbers: Vec<i32> = v.iter().filter(|x| *x % 2 != 0).map(|x| *x).collect();
> ```
>
> - `v.iter()` yields `&i32`, so the closure argument `x` is `&&i32`. The comparisons need a dereference: `**x % 2 != 0` or, as written with the `|x|` pattern auto-deref, `*x`.
> - `.map(|x| *x)` converts `&i32` back into `i32`; `.copied()` is the cleaner equivalent.
> - `collect()` needs a turbofish or an annotated binding: `Vec<i32>` here.

> **Question #2: Map to uppercase strings**
>
> Fill in the chain that turns `["hello", "world", "rust"]` into `["HELLO", "WORLD", "RUST"]`.

> **Answer #2: Map to uppercase strings**
>
> ```rust
> let v = vec!["hello", "world", "rust"];
> let uppercase_strings: Vec<String> = v.iter().map(|x| x.to_uppercase()).collect();
> ```
>
> `x` is `&&str`, and auto-deref lets `to_uppercase()` work without an explicit `*`. `to_uppercase()` returns an owned `String`, so the collected type is `Vec<String>`, not `Vec<&str>`.

### Summing and Transforming

#### Problem Statement

```rust
pub fn sum_array(arr: &[i32]) -> i32 {
    // TODO
}

pub fn transform_even_odd(slice: &mut [i32]) {
    // multiply even values by 2, subtract 1 from odd values
}
```

> **Question #1: Sum a slice**
>
> Implement `sum_array` with an iterator, without an explicit loop.

> **Answer #1: Sum a slice**
>
> ```rust
> arr.iter().sum()
> ```
>
> `Iterator::sum` needs to know the output type. Here it is fixed by the return type `i32`, so no turbofish is needed; in a `let` binding you would write `arr.iter().sum::<i32>()`.

> **Question #2: Transform a mutable slice in place**
>
> Implement `transform_even_odd`.

> **Answer #2: Transform a mutable slice in place**
>
> ```rust
> for value in slice.iter_mut() {
>     if *value % 2 == 0 {
>         *value *= 2;
>     } else {
>         *value -= 1;
>     }
> }
> ```
>
> `iter_mut()` yields `&mut i32`; every read or write goes through `*value`. The parameter is `&mut [i32]`, so no ownership is transferred and the caller sees the changes. Use `slice.iter()` if you only need to read.

### Nested Patterns in Closures

#### Problem Statement

```rust
let v = vec![("apple", 3), ("banana", 2), ("cherry", 5), ("date", 1)];
// find the quantity of cherries
```

> **Question #1: Destructure a tuple inside `map`**
>
> Fill in the expression that yields `Option<i32>` for the quantity of index 2, then print it.

> **Answer #1: Destructure a tuple inside `map`**
>
> ```rust
> let quantity = v.get(2).map(|(_, q)| q);
>
> match quantity {
>     Some(q) => println!("There are {} cherries", q),
>     None => println!("Cherries not found"),
> }
> ```
>
> - `v.get(2)` returns `Option<&(&str, i32)>`.
> - The closure pattern `|(_, q)|` destructures the tuple; because the tuple is behind a reference, `q` is bound by reference and, under match ergonomics, ends up usable as `&i32` that auto-derefs in `println!`.
> - `map` is the right tool here: it transforms an `Option` without unwrapping and propagates `None`.

## Strings

### `String` vs `&str`

#### Problem Statement

Rust has two main string types:

- **`String`** — owned, heap-allocated, growable.
- **`&str`** — a borrowed string slice, typically a literal or a view into a `String`.

```rust
pub fn clean_string(s: &str) -> String {
    // trim, then lowercase
}
```

> **Question #1: Trim and lowercase**
>
> Fill in the body.

> **Answer #1: Trim and lowercase**
>
> ```rust
> s.trim().to_lowercase()
> ```
>
> - `trim()` returns `&str` (no allocation); `to_lowercase()` allocates and returns `String`, which matches the return type — the extra `.to_string()` seen in some solutions is redundant.
> - Taking `s: &str` instead of `&String` lets the function accept literals, `String` references (via deref coercion) and slices.
> - `.chars()` and `.bytes()` are already iterators, so no `.iter()` is needed.

> **Question #2: Case-insensitive contains**
>
> Implement `contains_word(text: &str, word: &str) -> bool`.

> **Answer #2: Contains word**
>
> ```rust
> text.to_lowercase().contains(&word.to_lowercase())
> ```
>
> `contains` takes a `&str` pattern, so the `String` returned by `to_lowercase()` must be borrowed with `&`. Allocating twice is fine for clarity; a case-insensitive matcher crate avoids it in hot paths.

### Split, Trim, and Normalise

#### Problem Statement

```rust
/// Split by the delimiter and trim each part.
pub fn split_and_trim(s: &str, delimiter: char) -> Vec<String> { }

/// Replace all whitespace runs with a single space, then trim.
pub fn normalize_whitespace(s: &str) -> String { }
```

> **Question #1: Split and trim each part**
>
> Fill in `split_and_trim` so `" apple ,  banana  , cherry "` becomes `["apple", "banana", "cherry"]`.

> **Answer #1: Split and trim each part**
>
> ```rust
> s.split(delimiter).map(|part| part.trim().to_string()).collect()
> ```
>
> - `split(char)` yields `&str` items; `.trim()` narrows each, then `.to_string()` makes them owned.
> - `collect()` infers `Vec<String>` from the return type.
> - Use `split_whitespace()` when the delimiter is "any run of whitespace".

> **Question #2: Normalise whitespace**
>
> Fill in `normalize_whitespace` so `"  too   many    spaces   here  "` becomes `"too many spaces here"`.

> **Answer #2: Normalize whitespace**
>
> ```rust
> s.split_whitespace().collect::<Vec<_>>().join(" ")
> ```
>
> `split_whitespace()` already skips leading/trailing whitespace and collapses runs, so `trim()` is unnecessary. `join` is only defined on slices of `&str`, hence the intermediate `collect::<Vec<_>>()`. A silent allocation per call; for hot paths use `write!` into a pre-sized `String`.

### Replacement and Concatenation

#### Problem Statement

```rust
pub fn replace_word(text: &str, from: &str, to: &str) -> String { }

pub fn concat_with_separator(parts: &[&str], sep: &str) -> String {
    // do NOT use .join()
}
```

> **Question #1: Replace every occurrence**
>
> Implement `replace_word`.

> **Answer #1: Replace every occurrence**
>
> ```rust
> text.replace(from, to)
> ```
>
> `str::replace` takes a pattern (here `&str`) and a replacement, returning a new `String`; it replaces **all** occurrences. `replacen(from, to, 1)` replaces only the first.

> **Question #2: Join with a separator by hand**
>
> Implement `concat_with_separator` so `["a","b","c"]` with `", "` gives `"a, b, c"`, using only `push_str`.

> **Answer #2: Join with a separator by hand**
>
> ```rust
> let mut s = String::new();
> if parts.is_empty() {
>     return s;
> }
>
> for part in &parts[..parts.len() - 1] {
>     s.push_str(part);
>     s.push_str(sep);
> }
> s.push_str(parts.last().unwrap());
> s
> ```
>
> The key idea is to emit the separator only **between** items, so the last element is appended after the loop. `parts.len() - 1` would underflow on an empty slice (panicking on `usize`), hence the early return.

## Formatting and the `Display` Trait

### `format!` and Named Arguments

#### Problem Statement

```rust
pub fn build_greeting(name: &str, age: u32) -> String {
    // "Hello, {name}! You are {age} years old."
}
```

> **Question #1: Build a greeting**
>
> Fill in the body using `format!`.

> **Answer #1: Build a greeting**
>
> ```rust
> format!("Hello, {name}! You are {age} years old.", name = name, age = age)
> ```
>
> Inline capture (`{name}`) already looks up the `name` variable, so the `name = name` arguments are redundant and can be dropped. `format!` returns `String` and never fails, unlike `write!`.

### `write!` into a `String`

#### Problem Statement

```rust
use std::fmt::Write;

pub fn build_list(items: &[&str]) -> String {
    // "1. item1\n2. item2\n3. item3"  (no trailing newline)
}
```

> **Question #1: Build a numbered list**
>
> Fill in the body; the result must have no trailing newline.

> **Answer #1: Build a numbered list**
>
> ```rust
> let mut output = String::new();
> for (i, item) in items.iter().enumerate() {
>     let _ = write!(output, "{}. {}\n", i + 1, item);
> }
> if output.ends_with('\n') {
>     output.pop();
> }
> output
> ```
>
> - `write!` into a `String` requires `use std::fmt::Write;` — the `std::io::Write` import does **not** work.
> - `write!` returns `Result`, which must be handled: `let _ =` or `?` (writing into a `String` cannot fail, but the type still appears).
> - `enumerate()` gives a zero-based index, so `i + 1` produces the 1-based numbering.

### Implementing `Display`

#### Problem Statement

```rust
pub struct Person {
    pub name: String,
    pub age: u32,
}

// Format: "Name (Age years old)"
impl Display for Person { }
```

> **Question #1: Implement `Display` for `Person`**
>
> Fill in the `fmt` method so `println!("{}", person)` prints `Bob (25 years old)`.

> **Answer #1: Implement `Display` for `Person`**
>
> ```rust
> impl Display for Person {
>     fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
>         write!(f, "{} ({} years old)", self.name, self.age)
>     }
> }
> ```
>
> - The signature, `fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result`, must match the trait exactly.
> - Return the `write!` result as the last expression; `.unwrap()` is acceptable inside `fmt`, but returning `fmt::Result` is cleaner.
> - `Display` enables `{}` and `.to_string()`; `Debug` (usually derived with `#[derive(Debug)]`) enables `{:?}`.

### Width and Alignment Specifiers

#### Problem Statement

```text
| Name  | Age |
|-------|-----|
| Alice | 30  |
| Bob   | 25  |
```

> **Question #1: Pad a cell to a computed width**
>
> Given `widths: Vec<usize>` computed as the per-column maximum, fill in the `write!` call that renders `| Alice | 30  |` with left alignment.

> **Answer #1: Pad a cell to a computed width**
>
> ```rust
> let _ = write!(s, "| {:<width$} ", cell, width = widths[i]);
> ```
>
> - `{:<width$}` means left-aligned and padded to a runtime `width`; `>`, `^` are right and centre, and omitting the arrow defaults to right-alignment for numbers.
> - `width$` reads the named argument `width`, so any computed length can be used.
> - The separator row is `|` + `"-".repeat(width + 2)` because the two surrounding spaces are part of the cell's padding.

## Option and Result

### The Two Enums

#### Problem Statement

| | `Option<T>` | `Result<T, E>` |
|---|---|---|
| Meaning | presence / absence | success / failure |
| Variants | `Some(T)` / `None` | `Ok(T)` / `Err(E)` |

```rust
pub enum Option<T> { None, Some(T) }
pub enum Result<T, E> { Ok(T), Err(E) }
```

> **Question #1: Which type does each function return?**
>
> (a) `find_largest(&[i32]) -> ?` when the slice may be empty.
> (b) `divide(a: f64, b: f64) -> ?` when `b` may be `0.0`.

> **Answer #1: Which type does each function return?**
>
> (a) `Option<i32>` — an empty slice has no largest element, and this is absence, not an error.
> (b) `Result<f64, String>` — dividing by zero is a failure with a reason, so the caller can report it.
>
> The rule of thumb: use `Option` when "nothing" is a normal, expected state; use `Result` when the caller must be told *why* something went wrong.

> **Question #2: Extract the largest value**
>
> `slice.iter().max()` returns `Option<&i32>`. Fill in the `match` that returns `Option<i32>`.

> **Answer #2: Extract the largest value**
>
> ```rust
> match slice.iter().max() {
>     Some(&x) => Some(x),
>     None => None,
> }
> ```
>
> `max()` yields `Option<&i32>`, so the pattern `Some(&x)` dereferences the reference and binds `x: i32`. `Some(x) => Some(x)` with no `&` would be a type error. `slice.iter().max().copied()` achieves the same thing more concisely.

### `map_err` and `?`

#### Problem Statement

```rust
pub fn divide(a: f64, b: f64) -> Result<f64, String> {
    // Err("Cannot divide by zero") if b == 0.0
}

pub fn parse_int(s: &str) -> Result<i32, String> {
    // parse, mapping any error to a message
}
```

> **Question #1: Return an error early**
>
> Fill in `divide`.

> **Answer #1: Return an error early**
>
> ```rust
> if b == 0.0 {
>     return Err("Cannot divide by zero".to_string());
> }
> Ok(a / b)
> ```
>
> `Err(...)` carries a `String` error and `Ok(a / b)` the success value. The `Ok(..)` is the final expression, so no `return` is needed.

> **Question #2: Parse and remap the error**
>
> Implement `parse_int` with `parse` and `map_err`.

> **Answer #2: Parse and remap the error**
>
> ```rust
> s.trim().parse::<i32>().map_err(|_| "Invalid integer".to_string())
> ```
>
> - `parse` returns `Result<i32, ParseIntError>`; `map_err` replaces only the error side, leaving `Ok` untouched.
> - `.parse::<i32>()` or an annotated binding is required — `parse()` is generic.
> - Rewriting the same logic with `?` needs an error type that converts:
>   ```rust
>   let v: i32 = s.trim().parse().map_err(|_| "Invalid integer".to_string())?;
>   Ok(v)
>   ```

### Community Parsing: `FromStr`

#### Problem Statement

```rust
#[derive(Debug, PartialEq, Clone)]
pub struct Color { pub r: u8, pub g: u8, pub b: u8 }

// format: "r,g,b", e.g. "255,128,0"
impl FromStr for Color {
    type Err = String;
    // TODO
}
```

> **Question #1: Implement `FromStr` for `Color`**
>
> Fill in `from_str` so that `"255,128,0".parse::<Color>()` succeeds and `"red"` returns `Err`.

> **Answer #1: Implement `FromStr` for `Color`**
>
> ```rust
> fn from_str(s: &str) -> Result<Self, Self::Err> {
>     let parts: Vec<&str> = s.split(',').collect();
>     if parts.len() != 3 {
>         return Err("Expected exactly 3 values".to_string());
>     }
>     let r: u8 = parts[0].trim().parse().map_err(|_| "Invalid".to_string())?;
>     let g: u8 = parts[1].trim().parse().map_err(|_| "Invalid".to_string())?;
>     let b: u8 = parts[2].trim().parse().map_err(|_| "Invalid".to_string())?;
>     Ok(Color { r, g, b })
> }
> ```
>
> - `type Err` is an associated type and must be declared; `Self::Err` is then usable in the signature.
> - `?` returns early, but only after `map_err` makes the error type match exactly.
> - Field init shorthand `Color { r, g, b }` avoids repeating `r: r, g: g, b: b`.
> - `.parse()` without `unwrap()` keeps the function panic-free; `unwrap()` is only acceptable in tests.

### `?` and `ok_or`

#### Problem Statement

```rust
pub fn parse_key_value(s: &str) -> Result<(String, String), String> {
    // "name=Alice" -> ("name", "Alice"); no '=' -> Err
}

pub fn parse_list<T: FromStr>(s: &str, delimiter: char) -> Result<Vec<T>, String> {
    // "1,2,3" with ',' -> Ok(vec![1, 2, 3])
}
```

> **Question #1: Split once and convert `Option` into `Result`**
>
> Fill in `parse_key_value`.

> **Answer #1: Split once and convert `Option` into `Result`**
>
> ```rust
> let (key, value) = s.split_once('=').ok_or("Missing '='")?;
> Ok((key.trim().to_string(), value.trim().to_string()))
> ```
>
> - `split_once` returns `Option<(&str, &str)`, which the destructuring pattern covers.
> - `ok_or` turns `Option<T>` into `Result<T, E>`, giving `?` something to propagate. Use `ok_or_else(|| ...)` when the error message requires allocation.
> - `to_string()` is needed because the tuple holds owned `String`s, not `&str`.

> **Question #2: Collect into a `Result`**
>
> Implement `parse_list` in one iterator chain.

> **Answer #2: Collect into a Result**
>
> ```rust
> s.split(delimiter).map(|item| item.trim().parse::<T>().map_err(|_| "Invalid".to_string())).collect()
> ```
>
> `collect()` can build `Result<Vec<T>, E>` from an iterator of `Result<T, E>`: it stops at the first `Err` and otherwise gathers every `Ok`. This works because `Result` implements `FromIterator`. Use `parse::<T>()` (not `parse::<i32>()`) because `T` is generic.

## Structs, `impl`, and Traits

### Inherent `impl` Blocks

#### Problem Statement

```rust
struct Rectangle { width: u32, height: u32 }

impl Rectangle {
    // method area(&self) -> u32
    // associated function new(width, height) -> Rectangle
}
```

> **Question #1: Write a method and an associated function**
>
> Fill in the two functions and the call site in `main`.

> **Answer #1: Write a method and an associated function**
>
> ```rust
> impl Rectangle {
>     fn area(&self) -> u32 {
>         self.width * self.height
>     }
>
>     fn new(width: u32, height: u32) -> Rectangle {
>         Rectangle { width, height }
>     }
> }
>
> fn main() {
>     let rect = Rectangle::new(10, 20);
>     println!("The area of the rectangle is {}", rect.area());
> }
> ```
>
> - A **method** takes `&self` (or `&mut self`, or `self`) and is called with `rect.area()`.
> - An **associated function** has no `self` and is called with `Rectangle::new(..)`; it typically constructs the value.
> - Field init shorthand `Rectangle { width, height }` works because the parameter names match the field names.

### Defining and Implementing a Trait

#### Problem Statement

```rust
struct Movie { title: String, director: String, release_year: u32, genre: String }

trait Details {
    fn description(&self) -> String;
    fn years_since_release(&self) -> u32;
}

impl Details for Movie { /* TODO */ }
```

> **Question #1: Implement the trait**
>
> Fill in both methods. Assume the current year is 2020 for `years_since_release`.

> **Answer #1: Implement the trait**
>
> ```rust
> impl Details for Movie {
>     fn description(&self) -> String {
>         format!(
>             "{}, released in {}, is a {} movie directed by {}.",
>             self.title, self.release_year, self.genre, self.director
>         )
>     }
>
>     fn years_since_release(&self) -> u32 {
>         2020 - self.release_year
>     }
> }
> ```
>
> - Trait methods borrow `self`, so a `&Movie` can be used without moving it.
> - Traits are Rust's interface mechanism, close in spirit to Java interfaces and C++ abstract classes.
> - `2020 - self.release_year` is `u32` arithmetic; a release year after 2020 would underflow and panic in debug builds.

> **Question #2: Why is a trait needed here?**
>
> Why write `trait Details` instead of putting `description` and `years_since_release` directly in `impl Movie`?

> **Answer #2: Why is a trait needed here?**
>
> An inherent `impl Movie { … }` would work but binds the behaviour to one concrete type. A trait names the behaviour once, so generic code can require it:
>
> ```rust
> fn print_any<T: Details>(item: &T) {
>     println!("{}", item.description());
> }
> ```
>
> Any other type (say `Series`) can later `impl Details` and be passed to the same function. A trait method can also call other methods of the same trait, which keeps the contract complete.

## Threads and Tokio

### `std::thread::spawn` and `move`

#### Problem Statement

```rust
use std::thread::{self, JoinHandle};

/// Sums the numbers on a separate thread and returns the total.
pub fn sum_in_thread(values: Vec<u64>) -> u64 { }

/// Spawns, returns the handle immediately.
/// Sums start + (start + 1) + ... + (start + steps - 1).
pub fn spawn_counter(start: u64, steps: u64) -> JoinHandle<u64> { }
```

> **Question #1: Spawn a thread that returns a value**
>
> Fill in `sum_in_thread`.

> **Answer #1: Spawn a thread that returns a value**
>
> ```rust
> let handle = thread::spawn(move || values.into_iter().sum());
> handle.join().unwrap()
> ```
>
> - `spawn` returns a `JoinHandle<T>`; `join()` blocks until the thread finishes and yields `Result<T, Box<dyn Any>>`.
> - `move` is mandatory: the closure may outlive the function, so it must own everything it touches. Without `move`, the compiler rejects the borrow with "argument requires that `values` is borrowed for `'static`".
> - `values.into_iter()` consumes the `Vec<u64>` and sums `u64`s, matching the return type.

> **Question #2: Return the handle without joining**
>
> Fill in `spawn_counter`.

> **Answer #2: Return the handle without joining**
>
> ```rust
> thread::spawn(move || (0..steps).map(|i| start + i).sum())
> ```
>
> The closure's return type is the handle's payload type, `JoinHandle<u64>` — no annotation needed because `sum()` is inferred from the return type. Calling `.join().unwrap()` on the returned handle blocks the caller.

### `async`/`await` and `#[tokio::main]`

#### Problem Statement

```rust
async fn say_world() {
    println!("world");
}

#[tokio::main]
async fn main() {
    // call say_world without running it yet, print "hello", then await
}
```

> **Question #1: Call an `async fn` lazily**
>
> Fill in `main` so the output is `hello` then `world`.

> **Answer #1: Call an `async fn` lazily**
>
> ```rust
> let op = say_world(); // just builds a future — nothing printed
> println!("hello");
> op.await;             // "world" is printed now
> ```
>
> - Calling an `async fn` returns a future (conceptually a zero-argument closure); the body only runs when the future is polled by `.await`.
> - Async code needs a runtime. `#[tokio::main]` rewrites `async fn main` into a sync `fn main` that builds a runtime and block-ons the future.
> - An `.await` suspends the current future and yields to the runtime — it does **not** mean the future has finished.

### `tokio::spawn` and Sequential vs Concurrent Handling

#### Problem Statement

```rust
let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
loop {
    let (socket, _) = listener.accept().await.unwrap();
    process(socket).await;   // version A
}
```

> **Question #1: Why does version A serve one client at a time?**
>
> And how do you change it so many connections are handled concurrently?

> **Answer #1: Why does version A serve one client at a time?**
>
> `process(socket).await` runs to completion before the loop returns to `accept()`, so the next connection is only accepted after the current one is closed:
>
> ```
> Client connects -> accept() -> read frame -> print + reply -> close -> accept()
> ```
>
> Spawn a task per socket instead:
>
> ```rust
> loop {
>     let (socket, _) = listener.accept().await.unwrap();
>     tokio::spawn(async move {
>         process(socket).await;
>     });
> }
> ```
>
> `tokio::spawn` hands the future to the runtime and returns a `JoinHandle`; tasks are lightweight (one allocation, ~64 bytes). The `async move` block takes ownership of `socket`. Awaiting the handle yields the task's return value: `let out = handle.await.unwrap();`.

### The `Send` Bound on Spawned Tasks

#### Problem Statement

```rust
use tokio::task::yield_now;
use std::rc::Rc;
```

> **Question #1: Which of these two tasks compiles?**
>
> ```rust
> // A
> tokio::spawn(async {
>     let rc = Rc::new("hello");
>     println!("{}", rc);
>     yield_now().await;
> });
>
> // B
> tokio::spawn(async {
>     let rc = Rc::new("hello");
>     yield_now().await;
>     println!("{}", rc);
> });
> ```

> **Answer #1: Which of these two tasks compiles?**
>
> **A compiles, B does not.**
>
> - Tasks spawned by `tokio::spawn` must be `Send`, because the multi-threaded runtime may move a task to another worker thread while it is suspended at `.await`.
> - An `async fn` becomes a state machine; every local that is still **alive across** an `.await` is stored in that state machine.
> - In B, `rc` is used after `yield_now().await`, so the non-`Send` `Rc` becomes part of the future, and the future is not `Send` — compile error.
> - In A, `rc` is dropped inside the inner scope before the `.await`, so it never enters the persisted state.
>
> Rule: all data held **across** `.await` must be `Send`. `Arc` replaces `Rc` in spawned tasks.

### Per-Connection State with Tokio

#### Problem Statement

```rust
async fn process(socket: TcpStream) {
    let mut db = HashMap::new();
    let mut connection = Connection::new(socket);
    // loop over frames
}
```

> **Question #1: Why is this `HashMap` not shared between clients?**
>
> Explain the lifetime of `db` and what to change to make it shared.

> **Answer #1: Why is this `HashMap` not shared between clients?**
>
> `db` is a local of `process`, so a fresh empty map is created for every connection and dropped when the connection ends — each client sees an isolated database.
>
> To share it, move the map outside `process` and hand every task a clone of an `Arc<Mutex<HashMap<String, Vec<u8>>>>`:
>
> ```rust
> let db = Arc::new(Mutex::new(HashMap::new()));
>
> loop {
>     let (socket, _) = listener.accept().await.unwrap();
>     let db = db.clone();
>     tokio::spawn(async move {
>         process(socket, db).await;
>     });
> }
> ```
>
> Use `tokio::sync::Mutex` when the lock is held across `.await`, and `std::sync::Mutex` otherwise. `Arc` (not `Rc`) is required because tasks must be `Send`.

## Scientific Computing with `ndarray`

### Array Construction

#### Problem Statement

```rust
use ndarray::{Array, ShapeBuilder};
```

| Constructor | Result |
|---|---|
| `Array::<f64, _>::zeros((1, 4))` | `[[0.0, 0.0, 0.0, 0.0]]` |
| `Array::<f64, _>::ones((1, 4))` | `[[1.0, 1.0, 1.0, 1.0]]` |
| `Array::<f64, _>::range(0., 5., 1.)` | `[0.0, 1.0, 2.0, 3.0, 4.0]` |
| `Array::<f64, _>::linspace(0., 5., 5)` | `[0.0, 1.25, 2.5, 3.75, 5.0]` |
| `Array::<f64, _>::eye(4)` | 4×4 identity |

> **Question #1: Build a shape with Fortran memory order**
>
> Fill in the line that creates a 1×4 `f64` array of zeros stored in column-major (Fortran) order.

> **Answer #1: Build a shape with Fortran memory order**
>
> ```rust
> let zeros = Array::<f64, _>::zeros((1, 4).f());
> ```
>
> `ShapeBuilder::f()` marks the shape as Fortran-order; `.stride_of`/`strides` then differ from the row-major default (`strides=[1, 1]` vs `[4, 1]`). The turbofish fixes the element type `f64` and lets `_` stand for the dimensionality.

> **Question #2: Fill an existing array**
>
> Start from `ones((1, 4))` and overwrite every element with `0.0`.

> **Answer #2: Fill an existing array**
>
> ```rust
> let mut ones = Array::<f64, _>::ones((1, 4));
> ones.fill(0.);
> ```
>
> `fill` needs `&mut self`, so the binding must be `mut`. It overwrites in place and returns `()`.

### Element Access and Shape-Dependent Construction

#### Problem Statement

Given CSI data where each row is a sample and columns alternate I/Q pairs:

```rust
pub fn amplitude(csi: &Array2<f64>) -> Array2<f64> {
    let (n, cols) = csi.dim();
    assert!(cols % 2 == 0, "Invalid CSI I/Q format");
    // TODO: one output column per I/Q pair, magnitude = hypot(i, q)
}
```

> **Question #1: Build an array from a closure over indices**
>
> Fill in the `Array2::from_shape_fn` call so element `(i, k)` is the amplitude of the pair `(2k, 2k+1)`.

> **Answer #1: Build an array from a closure over indices**
>
> ```rust
> Array2::from_shape_fn((n, cols / 2), |(i, k)| {
>     csi[[i, 2 * k + 1]].hypot(csi[[i, 2 * k]])
> })
> ```
>
> - `from_shape_fn` fills every index of the given shape lazily; no intermediate `Vec` is needed.
> - `Array2` is indexed with double brackets, `csi[[i, j]]` (a 2-tuple index), not `csi[i, j]` or `csi[i][j]`.
> - `.hypot()` computes $\sqrt{I^2 + Q^2}$ without overflow, which is what `amplitude` means here.

### Reductions, Windows, and FFT Peaks

#### Problem Statement

```rust
pub fn mean_std(x: &[f64]) -> (f64, f64) {
    // TODO
}
```

> **Question #1: Compute mean and standard deviation**
>
> Fill in `mean_std` in two lines using iterator sums.

> **Answer #1: Compute mean and standard deviation**
>
> ```rust
> let mean = x.iter().sum::<f64>() / x.len() as f64;
> let var = x.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / x.len() as f64;
> (mean, var.sqrt())
> ```
>
> - `sum::<f64>()` needs the turbofish because no return type pins the accumulator here.
> - `x.len() as f64` casts `usize` to `f64`; `powi(2)` squares a float with an integer exponent (cheaper than `powf(2.0)`).
> - This is the population variance (divide by $N$); for a sample standard deviation divide by $N-1$.

> **Question #2: Window, transform, and rank peaks**
>
> In an FFT peak finder, apply a Hann window and keep the five strongest bins. Which expression removes the DC offset and applies the window?

> **Answer #2: Window, transform, and rank peaks**
>
> ```rust
> let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
> Complex::new((v - mean) * w, 0.0)
> ```
>
> - Subtracting `mean` first removes DC, otherwise bin 0 swamps everything.
> - $w = 0.5 - 0.5\cos(2\pi i/N)$ is the Hann window: it tapers the ends so spectral leakage drops.
> - `i as f64 / n as f64` casts before dividing; `i / n` would be integer division and always `0`.
> - Ranking uses `peaks.sort_by(|a, b| b.1.total_cmp(&a.1))` then `peaks.truncate(5)`; `total_cmp` is the `f64`-safe ordering, unlike `partial_cmp().unwrap()` on NaN.

### Fallible File Loading

#### Problem Statement

```rust
pub fn load_csi(path: &Path) -> Result<Array2<f64>, Box<dyn Error>> {
    // try i8 first, fall back to f32, then convert to f64
}
```

> **Question #1: Fall back between element types**
>
> Fill in the body using `match` for the first attempt and `?` for the fallback.

> **Answer #1: Fall back between element types**
>
> ```rust
> let data = match read_npy::<_, Array2<i8>>(path) {
>     Ok(x) => x.mapv(|v| v as f64),
>     Err(_) => read_npy::<_, Array2<f32>>(path)?.mapv(f64::from),
> };
> Ok(data)
> ```
>
> - `mapv` applies a closure elementwise and returns a new array of the mapped type.
> - The `?` in the fallback branch propagates the second error, so the function returns the real reason it failed.
> - `Box<dyn Error>` lets you return any error type; in library code prefer `thiserror`-style enums with `?`.
