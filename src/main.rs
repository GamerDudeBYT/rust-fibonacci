use std::io;

fn main() {

    let mut range: String = String::new();

    println!("Input number of iterations:");

    io::stdin()
        .read_line(&mut range)
        .expect("Failed to read line");

    let range: i32 = match range.trim().parse() {
        Ok(num) => num,
        Err(_) => 1,
    };

    let mut previous: i32 = 0;
    for n in 1..range {
        let fib: i32 = fibonacci(previous, n);
        previous = n;
        println!("{}", fib);
    }
}

fn fibonacci(prev1: i32, prev2: i32) -> i32 {
    prev1 + prev2
}
