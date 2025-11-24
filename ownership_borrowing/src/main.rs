fn main() {
    let s1 = String::from("hello");
    let s2 = s1;   // ⛔ 소유권 이동 (move)
    //println!("{}", s1); // ❌ 컴파일 에러


    let s1 = String::from("hello");
    let s2 = &s1;   // 참조(Reference)

    println!("{}", s1); // OK
    println!("{}", s2); // OK



// 여기서 에러 나는 이유는:

// a가 불변 참조(&name)

// b가 가변 참조(&mut name)
// → 둘이 동시에 존재할 수 없음
    let mut name = String::from("jaehun");
    let b = &mut name;
    b.push_str(" hi");

    let a = &name;
    //let b = &name;

    println!("{a}");

}
