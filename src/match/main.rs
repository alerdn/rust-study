fn main() {
    let x = 2;

    // case
    match x {
        1 => println!("one"),
        2 => println!("two"),
        _ => println!("some number"),
    }

    // if x == 2
    if let 2 = x {
        println!("x is 2");
    }

    let numbers = vec![2, 2, 3, 2];
    let mut i = 0;

    while let 2 = numbers[i] {
        println!("2 found at index {i}");
        i += 1;
    }
}
