#![allow(clippy::ptr_arg)]

// TODO: Fix the compiler errors without changing anything except adding or
// removing references (the character `&`).

// Shouldn't take ownership
// Note: The function `get_char` is not supposed to take ownership of the string data,
//   so we should pass a reference to the string instead of the string itself.
fn get_char(data: &String) -> char {
    data.chars().last().unwrap()
}

// Should take ownership
// Note: The function `string_uppercase` is supposed to take ownership of the string data,
fn string_uppercase(mut data: String) {
    data = data.to_uppercase();

    println!("{data}");
}

fn main() {
    let data = "Rust is great!".to_string();

    get_char(&data);

    string_uppercase(data);
}
