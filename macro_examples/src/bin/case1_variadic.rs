// 케이스 1: 인자를 몇 개든 받기
// 실행: cargo run --bin case1_variadic
//
// 함수는 인자 개수가 정의에 고정되어 있다.
// 매크로는 받은 개수에 맞춰 코드를 만들어 내므로 개수가 자유롭다.

// 함수: 딱 2개만 받는다.
fn sum_two(a: i32, b: i32) -> i32 {
    a + b
}

// 매크로: 1개 이상이면 몇 개든 받는다.
// 규칙: 값이 하나면 그 값, 여러 개면 "첫 값 + 나머지의 합"으로 바꿔 쓴다.
macro_rules! sum {
    ($x:expr) => {
        $x
    };
    ($x:expr, $($rest:expr),+) => {
        $x + sum!($($rest),+)
    };
}

fn main() {
    println!("함수 sum_two(1, 2)        = {}", sum_two(1, 2));
    // sum_two(1, 2, 3);  // 주석을 풀면 컴파일 에러: 인자는 2개여야 함

    println!("매크로 sum!(1)            = {}", sum!(1));
    println!("매크로 sum!(1, 2)         = {}", sum!(1, 2));
    println!("매크로 sum!(1, 2, 3, 4, 5) = {}", sum!(1, 2, 3, 4, 5));

    // 표준 라이브러리의 같은 예: println! 과 vec!
    let v = vec![10, 20, 30, 40];
    println!("vec! 로 만든 벡터: {:?}, 길이 {}", v, v.len());
    println!("{} {} {}", "println!", "도", "인자 개수가 자유롭다");
}
