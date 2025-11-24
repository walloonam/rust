fn find_number(v: Vec<i32>, target: i32) -> Option<i32> {
    for n in v {
        if n == target {
            return Some(n);
        }
    }
    None
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("0으로 나누기 불가".to_string())
    } else {
        Ok(a / b)
    }
}


fn main() {
    let nums = vec![1, 2, 3];

    match find_number(nums, 4) {
        Some(v) => println!("찾았다: {}", v),
        None => println!("없음"),
    }

    match divide(10, 0) {
        Ok(v) => println!("결과 = {}", v),
        Err(e) => println!("에러: {}", e),
    }
}



