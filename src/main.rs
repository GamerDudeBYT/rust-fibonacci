fn main() {
    let mut previous: i32 = 0;
    for n in 1..100 {
        let fib: i32 = fibonacci(previous, n);
        previous = n;
        println!("{}", fib);
    }
}

fn fibonacci(prev1: i32, prev2: i32) -> i32 {
    prev1 + prev2
}
