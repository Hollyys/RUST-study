// 정수형 예제 (러스트 책 3.2절: 정수형, 정수 오버플로우, 수치 연산)
// 실행: cargo run
// 릴리즈 실행: cargo run --release   (6번 항목의 출력이 달라진다)

fn main() {
    // ── 1. 타입 추론과 타입 명시 ─────────────────────────────
    println!("== 1. 타입 추론과 타입 명시");

    let a = 5; // 타입을 안 적으면 정수는 i32
    let b: u8 = 200; // 변수 이름 뒤에 타입을 적는다
    let c = 57u8; // 값 뒤에 타입을 붙여도 된다 (b 와 같은 방식의 다른 표기)
    println!("a = {a}, b = {b}, c = {c}");

    // 타입을 꼭 적어야 하는 경우: parse() 는 결과 타입 후보가 여러 개다.
    let parsed: u32 = "42".parse().expect("Not a number!");
    println!("문자열 \"42\" 를 u32 로 변환: {parsed}");

    // ── 2. 부호 있는 타입(i)과 부호 없는 타입(u)의 범위 ──────
    println!("\n== 2. 타입별 범위");

    println!("i8    : {} ~ {}", i8::MIN, i8::MAX);
    println!("u8    : {} ~ {}", u8::MIN, u8::MAX);
    println!("i16   : {} ~ {}", i16::MIN, i16::MAX);
    println!("u16   : {} ~ {}", u16::MIN, u16::MAX);
    println!("i32   : {} ~ {}", i32::MIN, i32::MAX);
    println!("u32   : {} ~ {}", u32::MIN, u32::MAX);
    println!("i64   : {} ~ {}", i64::MIN, i64::MAX);
    println!("u64   : {} ~ {}", u64::MIN, u64::MAX);
    println!("isize : {} ~ {}", isize::MIN, isize::MAX);
    println!("usize : {} ~ {}", usize::MIN, usize::MAX);
    println!("이 컴퓨터에서 usize 는 {} 비트", usize::BITS);

    // 아래 줄들의 주석을 풀면 컴파일 에러: 리터럴이 타입의 범위를 벗어난다.
    // let too_big: u8 = 256;
    // let negative: u8 = -1;

    // ── 3. 정수 리터럴 표기법 ────────────────────────────────
    println!("\n== 3. 정수 리터럴 표기법 (전부 10진수로 출력)");

    let decimal = 98_222; // _ 는 읽기 편하라고 넣는 구분자
    let hex = 0xff; // 16진
    let octal = 0o77; // 8진
    let binary = 0b1111_0000; // 2진
    let byte = b'A'; // 바이트 (u8 전용): 문자 A 의 코드값
    println!("98_222      = {decimal}");
    println!("0xff        = {hex}");
    println!("0o77        = {octal}");
    println!("0b1111_0000 = {binary}");
    println!("b'A'        = {byte}");
    println!("1_000 == 1000 ? {}", 1_000 == 1000);

    // ── 4. 산술 연산 ─────────────────────────────────────────
    println!("\n== 4. 산술 연산");

    println!("5 + 10  = {}", 5 + 10);
    println!("10 - 25 = {}", 10 - 25);
    println!("4 * 30  = {}", 4 * 30);
    println!("7 / 2   = {}   <- 정수 나눗셈은 소수점 이하를 버린다", 7 / 2);
    println!("-5 / 3  = {}  <- 0 쪽으로 버린다", -5 / 3);
    println!("7.0 / 2.0 = {} <- 소수점이 필요하면 실수로 계산한다", 7.0 / 2.0);
    println!("43 % 5  = {}   <- 나머지", 43 % 5);

    // ── 5. 타입이 다른 정수끼리는 바로 계산할 수 없다 ────────
    println!("\n== 5. 타입 맞추기");

    let small: u8 = 10;
    let big: u32 = 1000;
    // 아래 줄의 주석을 풀면 컴파일 에러: u8 과 u32 는 서로 다른 타입이다.
    // let mixed = small + big;
    let mixed = u32::from(small) + big; // 작은 타입을 큰 타입으로 바꾼 뒤 계산
    println!("u32::from(small) + big = {mixed}");

    // ── 6. 정수 오버플로우 ───────────────────────────────────
    println!("\n== 6. 정수 오버플로우 (u8 의 최댓값은 255)");

    let max: u8 = 255;

    // 넘칠 수 있는 계산을 의도적으로 다루는 네 가지 메서드.
    println!("255.wrapping_add(1)    = {}", max.wrapping_add(1)); // 한 바퀴 돈다
    println!("255.checked_add(1)     = {:?}", max.checked_add(1)); // 넘치면 None
    println!("250.checked_add(1)     = {:?}", 250u8.checked_add(1)); // 안 넘치면 Some(값)
    println!("255.overflowing_add(1) = {:?}", max.overflowing_add(1)); // (값, 넘쳤는지)
    println!("255.saturating_add(1)  = {}", max.saturating_add(1)); // 최댓값에서 멈춘다

    // 그냥 + 로 넘치게 하면 빌드 종류에 따라 동작이 다르다.
    //   디버그 빌드 (cargo run)          : 패닉으로 프로그램이 멈춘다
    //   릴리즈 빌드 (cargo run --release): 멈추지 않고 0 이 된다
    // black_box 는 컴파일러가 값을 미리 계산해 버리지 못하게 막는다.
    // 이게 없으면 255 + 1 이 넘친다는 것을 컴파일러가 빌드 때 알아채고 에러를 낸다.
    let one = std::hint::black_box(1u8);
    println!("이제 255 + 1 을 + 연산자로 계산한다...");
    let overflowed = max + one;
    println!("255 + 1 = {overflowed}   <- 이 줄이 보이면 릴리즈 빌드다");
}
