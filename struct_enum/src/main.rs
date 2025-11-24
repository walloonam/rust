// ❗ 문제
// 자동차(Car) struct 만들기
// brand: String
// year: u32
// kind: CarType(enum)
// CarType(enum)은 아래 3개:
// Gasoline
// Diesel
// Electric
// 생성해서 match로 출력하기

struct Car {
    brand: String,
    year: u32,
    kind: CarType
}

enum CarType {
    Gasoline,
    Diesel,
    Electric,   
}


fn main() {
    let car = Car{
        brand: "Hyundai".to_string(),
        year: 2024,
        kind: CarType::Electric,
    };
    match car.kind {
        CarType::Gasoline => println!("가솔린"),
        CarType::Diesel => println!("경유"),
        CarType::Electric => println!("전기"),
    };
}
