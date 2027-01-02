// 케이스 2: 문자열 안의 내용을 컴파일할 때 검사하기
// 실행: cargo run --bin case2_compile_check
//
// println! 은 컴파일할 때 "{}" 의 개수와 넘긴 값의 개수를 맞춰 본다.
// 함수는 문자열을 그냥 값으로 받기 때문에 실행해 봐야 문제를 알 수 있다.

// 함수로 흉내 낸 출력: "{}" 자리에 값을 순서대로 끼워 넣는다.
// 개수가 안 맞아도 컴파일은 통과하고, 실행 결과가 조용히 틀린다.
fn print_fn(format: &str, values: &[i32]) {
    let mut out = String::from(format);
    for v in values {
        out = out.replacen("{}", &v.to_string(), 1);
    }
    println!("{out}");
}

fn main() {
    let a = 1;
    let b = 2;

    // 매크로: 개수가 맞으면 정상.
    println!("매크로: a={} b={}", a, b);

    // 아래 줄의 주석을 풀고 cargo build 를 하면 실행 전에 컴파일 에러가 난다.
    //   error: 2 positional arguments in format string, but there is 1 argument
    // println!("매크로: a={} b={}", a);

    // 함수: 값이 하나 모자라도 컴파일된다. 출력에 "{}" 가 그대로 남는다.
    print_fn("함수:   a={} b={}", &[a, b]);
    print_fn("함수:   a={} b={}  <- 값이 모자란데도 컴파일됨", &[a]);
}
