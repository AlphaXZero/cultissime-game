fn main() {
    println!("Hello, world!");

    let c = calcul(5);
    println!("oui {c}");
}

// Version C
fn calcul(x: i32) -> i32 {
    x + 1;
    x * 2
}
