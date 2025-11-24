fn main() {
    //let v = vec![1, 2, 3];
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    println!("{}", v[0]);   // 1

    //option
    if let Some(value) = v.get(2) {
        println!("세 번째 값: {}", value);
    }
    //반복문
    for x in &v {
        println!("{}", x);
    }

    let mut s = String::from("hello");
    s.push('!');
    s.push_str(" world");

    let a = String::from("hello");
    let b = String::from(" world");
    let c = a + &b;  // a는 move 되고 b는 빌림

    println!("s : {s}, \nc : {c}");


    let mut cars = Vec::new();
    cars.push(Car {
        brand: "Hyundai".to_string(),
        year: 2024,
    });

  
    cars.push(Car {
        brand: "BMW".to_string(),
        year: 2020,
    });

  
    cars.push(Car {
        brand: "Tesla".to_string(),
        year: 2023,
    });

    for car in &cars {
        println!{"{} - {}", car.brand, car.year};
    }

    match cars.get(0) {
        Some(car) => println!("두 번째 자동차: {} - {}", car.brand, car.year),
        None => println!("두 번째 자동차 없음"),
    }

}


struct Car {
    brand: String,
    year: u32,
}
