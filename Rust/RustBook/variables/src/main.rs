fn main() {
    let mut x = 5;
    println!("x is {x}");
    x += 10;
    println!("x is {x}");
    let x = 6;
    println!("x is {x}");

    let y = 5;
    let y = y + 1;

    {
        let y = y + 10;
        println!("y in inner scope is {y}");
    }
    println!("y normally is {y}");

    let tup: (i32, f64, u8) = (-300, 5.3, 42);
    println!("tuple: {tup:?}");

    let (a, b, c) = tup;
    println!("b is {b}");
    println!("first one is {}", tup.0);

    let tab: [i32; 5] = [-1, -5, 5, 6, 7];
    println!("tab is: {:?}", tab);
}
