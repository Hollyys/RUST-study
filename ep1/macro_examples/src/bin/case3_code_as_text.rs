// 케이스 3: 코드 자체를 글자로 얻기
// 실행: cargo run --bin case3_code_as_text
//
// 함수는 계산이 끝난 값만 받는다. 그 값이 어떤 식에서 나왔는지는 모른다.
// 매크로는 식을 코드 그대로 받기 때문에 식의 글자, 파일 이름, 줄 번호를 알 수 있다.

// 함수: 값 6 만 전달받는다.
fn show_fn(value: i32) {
    println!("함수가 아는 것:   값 = {value}");
}

// 매크로: stringify! 로 식을 글자로 바꾸고, file!/line! 으로 위치를 얻는다.
macro_rules! show {
    ($e:expr) => {
        println!(
            "매크로가 아는 것: [{}:{}] {} = {}",
            file!(),
            line!(),
            stringify!($e),
            $e
        )
    };
}

fn main() {
    let x = 3;

    show_fn(x * 2);
    show!(x * 2);

    // 표준 라이브러리의 같은 예: dbg!
    // 식과 값을 함께 출력하고, 값을 그대로 돌려주므로 식 중간에 끼워 쓸 수 있다.
    let y = dbg!(x * 2) + 1;
    dbg!(y);

    // assert_eq! 도 같은 원리로, 실패하면 파일과 줄 번호를 알려 준다.
    assert_eq!(y, 7);
    println!("assert_eq!(y, 7) 통과");
}
