// 케이스 4: 인자를 실행하지 않고 건너뛰기
// 실행 (디버그): cargo run --bin case4_skip_evaluation
// 실행 (릴리즈): cargo run --release --bin case4_skip_evaluation
//
// 함수는 호출하기 전에 인자를 반드시 먼저 계산한다.
// 매크로는 받은 코드를 쓸지 말지 고를 수 있어서, 아예 실행하지 않을 수 있다.

fn expensive_check() -> bool {
    println!("    (expensive_check 실행됨)");
    true
}

// 함수: enabled 가 false 여도, 넘기는 쪽에서 이미 expensive_check() 를 실행해 버린다.
fn check_fn(enabled: bool, result: bool) {
    if enabled && !result {
        panic!("검사 실패");
    }
}

// 매크로: enabled 가 false 면 $check 코드에 도달하지 않는다.
macro_rules! check {
    ($enabled:expr, $check:expr) => {
        if $enabled && !$check {
            panic!("검사 실패");
        }
    };
}

fn main() {
    println!("1) 함수, enabled = false");
    check_fn(false, expensive_check());

    println!("2) 매크로, enabled = false");
    check!(false, expensive_check());
    println!("    (아무것도 실행되지 않음)");

    // 표준 라이브러리의 같은 예: debug_assert!
    // 디버그 빌드에서는 검사하고, 릴리즈 빌드에서는 검사를 건너뛴다.
    println!("3) debug_assert!  <- 디버그와 릴리즈의 출력이 다르다");
    debug_assert!(expensive_check());

    if cfg!(debug_assertions) {
        println!("지금은 디버그 빌드: 3번에서 expensive_check 가 실행됐다");
    } else {
        println!("지금은 릴리즈 빌드: 3번에서 expensive_check 가 실행되지 않았다");
    }
}
