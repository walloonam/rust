fn main() {
    println!("Hello, world!");
    let x = 10;   // 수정 불가
    let mut y = 20; // mut 붙이면 수정 가능

    y = 30;
//  x = 20; 
    println!("{}", y);
    println!("y : {} , x : {}", y, x);

    let a: i32 = 10;
    let b: f64 = 3.14;
    let is_ok: bool = true;
    let name: &str = "jaehun";

    println!{"a : {a}, b : {b}, is_ok : {is_ok}, name : {name} "}

    let result = add(3, 5);
    println!("{}", result);

    if x > 10 {
        println!("크다");
    } else {
        println!("작거나 같다");
    }

    for i in 0..5 {
        println!("{}", i);   // 0~4
    }

    let mut n = 0;

    loop {
        if n == 3 { break; }
        println!("{}", n);
        n += 1;
    }

}

fn add(a: i32, b: i32) -> i32 {
    a + b
}