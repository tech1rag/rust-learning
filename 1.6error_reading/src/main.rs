fn main() {
    let name = "Ferris";
    println!("Hello, {name}!"); // error fixed from {nme} to {name}
}

/* Output: 
❯ cargo check 
    Checking error_reading v0.1.0 (/home/chirag/Documents/Projects/rust_journey/1.6error_reading)
error[E0425]: cannot find value `nme` in this scope
 --> src/main.rs:3:23
  |
3 |     println!("Hello, {nme}!");
  |                       ^^^ not found in this scope
  |
help: a local variable with a similar name exists
  |
3 |     println!("Hello, {name}!");
  |                        +

For more information about this error, try `rustc --explain E0425`.
error: could not compile `error_reading` (bin "error_reading") due to 1 previous error
*/

/*Notice the parts: the error code ( E0425 ), the location ( src/main.rs:3:23 ), a label under the typo, and a help suggesting the
name you probably meant. Rust tells you what to fix.*/
