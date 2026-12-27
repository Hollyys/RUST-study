// 케이스 5: 새로운 코드 구조를 만들어 내기
// 실행: cargo run --bin case5_generate_code
//
// 함수는 실행 중에 값을 다룰 뿐이다. 타입에 기능을 붙이거나 새 함수를 만들 수는 없다.
// 매크로는 컴파일할 때 함수, 구현 코드 같은 "코드 구조"를 써낼 수 있다.

// (1) #[derive(...)]: 이 한 줄이 출력(Debug), 복사(Clone), 비교(PartialEq) 코드를 자동으로 만든다.
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

// derive 없이 같은 타입을 만들면 아무 기능도 없다.
struct PlainPoint {
    x: i32,
    y: i32,
}

// (2) 직접 만든 매크로로 함수 여러 개를 찍어 내기.
// make_unit_fn!(이름, 배수) 라고 쓰면 "값에 배수를 곱하는 함수"가 하나 만들어진다.
macro_rules! make_unit_fn {
    ($name:ident, $factor:expr) => {
        fn $name(value: i32) -> i32 {
            value * $factor
        }
    };
}

make_unit_fn!(km_to_m, 1000);
make_unit_fn!(hour_to_min, 60);
make_unit_fn!(kb_to_byte, 1024);

fn main() {
    let p = Point { x: 1, y: 2 };
    let q = p.clone(); // Clone 이 만들어 준 기능

    println!("p = {:?}", p); // Debug 가 만들어 준 기능
    println!("p == q ? {}", p == q); // PartialEq 가 만들어 준 기능

    let plain = PlainPoint { x: 1, y: 2 };
    // 아래 줄들의 주석을 풀면 컴파일 에러: PlainPoint 에는 그런 기능이 없다.
    // println!("{:?}", plain);
    // let copy = plain.clone();
    println!("PlainPoint 는 필드를 직접 꺼내야 한다: x={}, y={}", plain.x, plain.y);

    // 매크로가 만들어 낸 함수들. 소스 어디에도 fn km_to_m 이라고 쓴 적은 없다.
    println!("3 km   = {} m", km_to_m(3));
    println!("2 시간 = {} 분", hour_to_min(2));
    println!("4 KB   = {} byte", kb_to_byte(4));
}
