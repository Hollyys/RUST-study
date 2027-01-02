fn main() {
    fn double(v: u32) -> u32 {
    v * 2
    }

    let n = "42".parse().expect("...");
    let result = double(n);   // double 이 u32 를 받으므로 n 은 u32 로 정해짐
}
