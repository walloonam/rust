use std::fs;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::fs::OpenOptions;

//
// 1. 파일 전체 읽기
//
fn read_file(path: &str) -> Result<String, io::Error> {
    let content = fs::read_to_string(path)?;
    Ok(content)
}

//
// 2. 파일 한 줄씩 읽기
//
fn print_lines(path: &str) -> Result<(), io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        println!("> {}", line);
    }

    Ok(())
}

//
// 3. 파일 전체 쓰기 (덮어쓰기)
//
fn write_file(path: &str, content: &str) -> Result<(), io::Error> {
    fs::write(path, content)?;
    Ok(())
}

//
// 4. 파일에 ln 단위로 계속 추가 (append)
//
fn append_line(path: &str, line: &str) -> Result<(), io::Error> {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;

    writeln!(file, "{}", line)?;
    Ok(())
}

fn main() {
    // ===== 전체 읽기 =====
    match read_file("hello.txt") {
        Ok(content) => println!("파일 내용:\n{}", content),
        Err(e) => println!("에러 발생: {}", e),
    }

    // ===== 줄 단위 읽기 =====
    if let Err(e) = print_lines("hello.txt") {
        eprintln!("줄 읽기 에러: {}", e);
    }

    // ===== 파일 쓰기 (새로 쓰기) =====
    if let Err(e) = write_file("output.txt", "여기에 새 내용 덮어쓰기!") {
        eprintln!("쓰기 에러: {}", e);
    }

    // ===== 파일에 추가 (로그처럼) =====
    if let Err(e) = append_line("log.txt", "새 로그 한 줄 추가!") {
        eprintln!("Append 에러: {}", e);
    }
}
