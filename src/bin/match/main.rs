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

    let p = Point { x: 10, y: 20 };
    print_coords(&p);

    match p {
        Point { x: 0, y } => println!("x é usado no filtro e y recebe o valor de p.y: {}", y),
        Point { x, y } => println!(
            "é o último caso, onde não há filtro e os valores de x e y são binded: {}, {}",
            x, y
        ),
    }
}

struct Point {
    x: i32,
    y: i32,
}

fn print_coords(Point { x, y }: &Point) {
    println!("({}, {})", x, y)
}
